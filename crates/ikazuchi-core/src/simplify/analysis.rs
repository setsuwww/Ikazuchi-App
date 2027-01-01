use oxc::{
    ast::ast::{
        BinaryOperator, ConditionalExpression, Expression, IfStatement, Program, Statement,
        UnaryOperator,
    },
    ast_visit::Visit,
    span::GetSpan,
};

use super::result::{AnalysisFinding, DiffLine, SafetyLevel, SourceLocation};

const DEEP_NESTING_THRESHOLD: usize = 4;
const MAX_LCS_LINES: usize = 400;

pub(super) fn line_starts(source: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (idx, byte) in source.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(idx + 1);
        }
    }
    starts
}

pub(super) fn offset_to_line_col(source: &str, starts: &[usize], offset: usize) -> (usize, usize) {
    let clamped = offset.min(source.len());
    let line_idx = starts
        .partition_point(|&start| start <= clamped)
        .saturating_sub(1);
    let line_start = starts[line_idx];
    let column = source
        .get(line_start..clamped)
        .map(|slice| slice.chars().count())
        .unwrap_or_else(|| clamped.saturating_sub(line_start))
        + 1;
    (line_idx + 1, column)
}

pub(super) fn span_to_location(
    source: &str,
    starts: &[usize],
    start: usize,
    end: usize,
) -> SourceLocation {
    let (line, column) = offset_to_line_col(source, starts, start);
    let (end_line, end_column) = offset_to_line_col(source, starts, end.max(start));
    SourceLocation {
        line,
        column,
        end_line,
        end_column,
    }
}

fn is_known_boolean_expression(expression: &Expression<'_>) -> bool {
    matches!(
        expression,
        Expression::UnaryExpression(unary) if unary.operator == UnaryOperator::LogicalNot
    ) || matches!(expression, Expression::BooleanLiteral(_))
}

fn boolean_return_value(statement: &Statement<'_>) -> Option<bool> {
    let return_statement = match statement {
        Statement::ReturnStatement(return_statement) => return_statement,
        Statement::BlockStatement(block) if block.body.len() == 1 => match &block.body[0] {
            Statement::ReturnStatement(return_statement) => return_statement,
            _ => return None,
        },
        _ => return None,
    };

    let Expression::BooleanLiteral(boolean) = return_statement.argument.as_ref()? else {
        return None;
    };

    Some(boolean.value)
}

struct FindingDetails<'a> {
    rule: &'a str,
    title: &'a str,
    description: String,
    why_it_matters: &'a str,
    suggested_improvement: &'a str,
    start: u32,
    end: u32,
}

struct ReviewFindingCollector<'s> {
    source: &'s str,
    starts: &'s [usize],
    if_depth: usize,
    findings: Vec<AnalysisFinding>,
}

impl ReviewFindingCollector<'_> {
    fn push_finding(&mut self, details: FindingDetails<'_>) {
        let location = span_to_location(
            self.source,
            self.starts,
            details.start as usize,
            details.end as usize,
        );

        let id = format!("{}-{}-{}", details.rule, location.line, location.column);

        self.findings.push(AnalysisFinding {
            id,
            rule: details.rule.to_string(),
            title: details.title.to_string(),
            description: details.description,
            why_it_matters: details.why_it_matters.to_string(),
            suggested_improvement: details.suggested_improvement.to_string(),
            safety: SafetyLevel::Review,
            applied: false,
            location: Some(location),
        });
    }

    fn check_opaque_boolean_comparison(&mut self, expression: &Expression<'_>) {
        let Expression::BinaryExpression(binary) = expression else {
            return;
        };

        if !matches!(
            binary.operator,
            BinaryOperator::StrictEquality | BinaryOperator::StrictInequality
        ) {
            return;
        }

        let (operand, literal_value) = match (&binary.left, &binary.right) {
            (left, Expression::BooleanLiteral(boolean)) if !is_known_boolean_expression(left) => {
                (left, boolean.value)
            }
            (Expression::BooleanLiteral(boolean), right) if !is_known_boolean_expression(right) => {
                (right, boolean.value)
            }
            _ => return,
        };

        let operand_text = self
            .source
            .get(operand.span().start as usize..operand.span().end as usize)
            .unwrap_or("expression");

        let op_text = if binary.operator == BinaryOperator::StrictEquality {
            "==="
        } else {
            "!=="
        };

        self.push_finding(FindingDetails {
            rule: "opaque-boolean-comparison",
            title: "Explicit boolean comparison on unverified type",
            description: format!(
                "Condition compares `{operand_text}` using `{op_text} {literal_value}`, whose runtime type cannot be proven boolean from syntax alone."
            ),
            why_it_matters: "Removing strict boolean comparisons on non-boolean values (such as numbers, strings, or objects) changes runtime behavior.",
            suggested_improvement: "Keep the explicit comparison unless you confirm the value is strictly boolean, or narrow it explicitly.",
            start: binary.span.start,
            end: binary.span.end,
        });
    }

    fn check_identical_boolean_branches(&mut self, statement: &IfStatement<'_>) {
        let Some(alternate) = statement.alternate.as_ref() else {
            return;
        };

        let Some(consequent_value) = boolean_return_value(&statement.consequent) else {
            return;
        };

        let Some(alternate_value) = boolean_return_value(alternate) else {
            return;
        };

        if consequent_value == alternate_value {
            self.push_finding(FindingDetails {
                rule: "identical-boolean-branch",
                title: "Both branches return the same boolean literal",
                description: format!(
                    "Both the `if` and `else` branches return `{consequent_value}`."
                ),
                why_it_matters: "Identical branches often hide a logic mistake, or the condition may exist only for its side effects.",
                suggested_improvement: "Verify the intended return values and confirm whether the condition performs side effects before simplifying.",
                start: statement.span.start,
                end: statement.span.end,
            });
        }
    }
}

impl<'a> Visit<'a> for ReviewFindingCollector<'_> {
    fn visit_if_statement(&mut self, statement: &IfStatement<'a>) {
        self.if_depth += 1;

        if self.if_depth >= DEEP_NESTING_THRESHOLD {
            self.push_finding(FindingDetails {
                rule: "deep-nesting",
                title: "Deeply nested conditional block",
                description: format!(
                    "Conditional nesting reached depth {} at this branch.",
                    self.if_depth
                ),
                why_it_matters: "Deeply nested branches increase cognitive load and make edge cases harder to trace and test.",
                suggested_improvement: "Consider guard clauses (early returns) or extracting cohesive helper functions where behavior stays identical.",
                start: statement.span.start,
                end: statement.span.end,
            });
        }

        self.check_opaque_boolean_comparison(&statement.test);
        self.check_identical_boolean_branches(statement);

        self.visit_expression(&statement.test);
        self.visit_statement(&statement.consequent);

        if let Some(alternate) = &statement.alternate {
            if matches!(alternate, Statement::IfStatement(_)) {
                // Keep `else if` chains at the same logical nesting level.
                self.if_depth -= 1;
                self.visit_statement(alternate);
                self.if_depth += 1;
            } else {
                self.visit_statement(alternate);
            }
        }

        self.if_depth -= 1;
    }

    fn visit_conditional_expression(&mut self, expression: &ConditionalExpression<'a>) {
        if let (Expression::BooleanLiteral(consequent), Expression::BooleanLiteral(alternate)) =
            (&expression.consequent, &expression.alternate)
            && consequent.value == alternate.value
        {
            self.push_finding(FindingDetails {
                rule: "identical-boolean-ternary",
                title: "Ternary branches return the same boolean literal",
                description: format!(
                    "Both branches of the conditional expression evaluate to `{}`.",
                    consequent.value
                ),
                why_it_matters: "Redundant conditional branches obscure intent and may mask a bug or a side-effect-only test expression.",
                suggested_improvement: "Confirm whether the condition has side effects or if one branch should return the opposite boolean.",
                start: expression.span.start,
                end: expression.span.end,
            });
        }

        self.visit_expression(&expression.test);
        self.visit_expression(&expression.consequent);
        self.visit_expression(&expression.alternate);
    }
}

pub(super) fn collect_review_findings(
    source: &str,
    starts: &[usize],
    program: &Program<'_>,
) -> Vec<AnalysisFinding> {
    let mut collector = ReviewFindingCollector {
        source,
        starts,
        if_depth: 0,
        findings: Vec::new(),
    };

    collector.visit_program(program);
    collector.findings
}

pub(super) fn compute_line_diff(original: &str, modified: &str) -> Vec<DiffLine> {
    if original == modified {
        return Vec::new();
    }

    let orig_lines: Vec<&str> = original.lines().collect();
    let mod_lines: Vec<&str> = modified.lines().collect();

    if orig_lines.len() > MAX_LCS_LINES || mod_lines.len() > MAX_LCS_LINES {
        return compute_prefix_suffix_diff(&orig_lines, &mod_lines);
    }

    let m = orig_lines.len();
    let n = mod_lines.len();
    let stride = n + 1;
    let mut dp = vec![0usize; (m + 1) * stride];

    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i * stride + j] = if orig_lines[i] == mod_lines[j] {
                dp[(i + 1) * stride + (j + 1)] + 1
            } else {
                dp[(i + 1) * stride + j].max(dp[i * stride + (j + 1)])
            };
        }
    }

    let mut diff = Vec::with_capacity(m.max(n));
    let (mut i, mut j) = (0usize, 0usize);

    while i < m && j < n {
        if orig_lines[i] == mod_lines[j] {
            diff.push(DiffLine {
                kind: "context".to_string(),
                original_line: Some(i + 1),
                modified_line: Some(j + 1),
                content: orig_lines[i].to_string(),
            });
            i += 1;
            j += 1;
        } else if dp[(i + 1) * stride + j] >= dp[i * stride + (j + 1)] {
            diff.push(DiffLine {
                kind: "removed".to_string(),
                original_line: Some(i + 1),
                modified_line: None,
                content: orig_lines[i].to_string(),
            });
            i += 1;
        } else {
            diff.push(DiffLine {
                kind: "added".to_string(),
                original_line: None,
                modified_line: Some(j + 1),
                content: mod_lines[j].to_string(),
            });
            j += 1;
        }
    }

    while i < m {
        diff.push(DiffLine {
            kind: "removed".to_string(),
            original_line: Some(i + 1),
            modified_line: None,
            content: orig_lines[i].to_string(),
        });
        i += 1;
    }

    while j < n {
        diff.push(DiffLine {
            kind: "added".to_string(),
            original_line: None,
            modified_line: Some(j + 1),
            content: mod_lines[j].to_string(),
        });
        j += 1;
    }

    diff
}

fn compute_prefix_suffix_diff(orig_lines: &[&str], mod_lines: &[&str]) -> Vec<DiffLine> {
    let mut prefix = 0usize;
    let min_len = orig_lines.len().min(mod_lines.len());

    while prefix < min_len && orig_lines[prefix] == mod_lines[prefix] {
        prefix += 1;
    }

    let mut suffix = 0usize;
    while suffix < min_len.saturating_sub(prefix)
        && orig_lines[orig_lines.len() - 1 - suffix] == mod_lines[mod_lines.len() - 1 - suffix]
    {
        suffix += 1;
    }

    let mut diff = Vec::new();

    for (idx, line) in orig_lines.iter().enumerate().take(prefix) {
        diff.push(DiffLine {
            kind: "context".to_string(),
            original_line: Some(idx + 1),
            modified_line: Some(idx + 1),
            content: (*line).to_string(),
        });
    }

    let orig_end = orig_lines.len().saturating_sub(suffix);
    for (idx, line) in orig_lines.iter().enumerate().take(orig_end).skip(prefix) {
        diff.push(DiffLine {
            kind: "removed".to_string(),
            original_line: Some(idx + 1),
            modified_line: None,
            content: (*line).to_string(),
        });
    }

    let mod_end = mod_lines.len().saturating_sub(suffix);
    for (idx, line) in mod_lines.iter().enumerate().take(mod_end).skip(prefix) {
        diff.push(DiffLine {
            kind: "added".to_string(),
            original_line: None,
            modified_line: Some(idx + 1),
            content: (*line).to_string(),
        });
    }

    let orig_tail_start = orig_lines.len().saturating_sub(suffix);
    let mod_tail_start = mod_lines.len().saturating_sub(suffix);

    for offset in 0..suffix {
        diff.push(DiffLine {
            kind: "context".to_string(),
            original_line: Some(orig_tail_start + offset + 1),
            modified_line: Some(mod_tail_start + offset + 1),
            content: orig_lines[orig_tail_start + offset].to_string(),
        });
    }

    diff
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_offsets_to_one_based_line_and_column() {
        let source = "const a = 1;\nconst b = 2;\n";
        let starts = line_starts(source);
        assert_eq!(offset_to_line_col(source, &starts, 0), (1, 1));
        assert_eq!(offset_to_line_col(source, &starts, 6), (1, 7));
        assert_eq!(offset_to_line_col(source, &starts, 13), (2, 1));
        assert_eq!(offset_to_line_col(source, &starts, 19), (2, 7));
    }

    #[test]
    fn computes_line_diff_for_modified_line() {
        let orig = "const a = 1;\nlet b = 2;\n";
        let next = "const a = 1;\nconst b = 2;\n";
        let diff = compute_line_diff(orig, next);
        assert_eq!(diff.len(), 3);
        assert_eq!(diff[0].kind, "context");
        assert_eq!(diff[1].kind, "removed");
        assert_eq!(diff[1].original_line, Some(2));
        assert_eq!(diff[2].kind, "added");
        assert_eq!(diff[2].modified_line, Some(2));
    }

    #[test]
    fn returns_empty_diff_when_unchanged() {
        let source = "const a = 1;\n";
        assert!(compute_line_diff(source, source).is_empty());
    }
}
