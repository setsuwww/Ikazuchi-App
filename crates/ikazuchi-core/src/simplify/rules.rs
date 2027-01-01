use std::collections::HashSet;

use oxc::{
    ast::ast::{
        BinaryOperator, Expression, IfStatement, LogicalOperator, Program, Statement,
        UnaryOperator, VariableDeclaration, VariableDeclarationKind,
    },
    ast_visit::{Visit, VisitMut},
    semantic::Scoping,
    span::GetSpan,
};

use super::result::SafetyLevel;

pub(super) struct AppliedTransformation {
    pub start: usize,
    pub end: usize,
    pub rule: String,
    pub title: String,
    pub description: String,
    pub why_it_matters: String,
    pub suggested_improvement: String,
    pub safety: SafetyLevel,
}

struct SourceEdit {
    start: usize,
    end: usize,
    replacement: String,
    rule: &'static str,
    title: &'static str,
    description: String,
    why_it_matters: &'static str,
    suggested_improvement: &'static str,
    safety: SafetyLevel,
}

struct ImmutableDeclarationCollector<'a> {
    scoping: &'a Scoping,
    declarations: HashSet<usize>,
}

impl<'a> oxc::ast_visit::Visit<'a> for ImmutableDeclarationCollector<'_> {
    fn visit_variable_declaration(&mut self, declaration: &VariableDeclaration<'a>) {
        if declaration.kind == VariableDeclarationKind::Let
            && !declaration.declare
            && !declaration.declarations.is_empty()
        {
            let all_immutable = declaration.declarations.iter().all(|declarator| {
                if declarator.init.is_none() || !declarator.id.is_binding_identifier() {
                    return false;
                }

                let Some(identifier) = declarator.id.get_binding_identifier() else {
                    return false;
                };

                let Some(symbol_id) = identifier.symbol_id.get() else {
                    return false;
                };

                !self.scoping.symbol_is_mutated(symbol_id)
            });

            if all_immutable {
                self.declarations.insert(declaration.span.start as usize);
            }
        }

        self.visit_variable_declarators(&declaration.declarations);
    }
}

pub fn collect_immutable_declarations(program: &Program<'_>, scoping: &Scoping) -> HashSet<usize> {
    let mut collector = ImmutableDeclarationCollector {
        scoping,
        declarations: HashSet::new(),
    };

    collector.visit_program(program);
    collector.declarations
}

struct SimplifyVisitor<'s> {
    source: &'s str,
    immutable_declarations: &'s HashSet<usize>,
    edits: Vec<SourceEdit>,
}

impl<'s> SimplifyVisitor<'s> {
    fn source_slice(&self, start: u32, end: u32) -> Option<&'s str> {
        self.source.get(start as usize..end as usize)
    }

    fn has_comments(&self, start: u32, end: u32) -> bool {
        self.source_slice(start, end)
            .is_none_or(|source| source.contains("/*") || source.contains("//"))
    }

    fn push_edit(&mut self, start: u32, end: u32, replacement: String, description: &str) {
        let (rule, title, why_it_matters, suggested_improvement, safety) =
            classify_rule(description);
        self.edits.push(SourceEdit {
            start: start as usize,
            end: end as usize,
            replacement,
            rule,
            title,
            description: description.into(),
            why_it_matters,
            suggested_improvement,
            safety,
        });
    }

    // Existing rule: merge nested if statements.
    fn add_nested_if(&mut self, statement: &IfStatement<'_>) {
        if statement.alternate.is_some() {
            return;
        }

        let Statement::BlockStatement(block) = &statement.consequent else {
            return;
        };

        if block.body.len() != 1 {
            return;
        }

        let Statement::IfStatement(inner) = &block.body[0] else {
            return;
        };

        if inner.alternate.is_some() {
            return;
        }

        if !matches!(
            &inner.consequent,
            Statement::BlockStatement(_) | Statement::ExpressionStatement(_)
        ) {
            return;
        }

        let span = statement.span;

        if self.has_comments(span.start, span.end) {
            return;
        }

        let Some(outer_source) =
            self.source_slice(statement.test.span().start, statement.test.span().end)
        else {
            return;
        };

        let Some(inner_source) = self.source_slice(inner.test.span().start, inner.test.span().end)
        else {
            return;
        };

        let Some(body_source) =
            self.source_slice(inner.consequent.span().start, inner.consequent.span().end)
        else {
            return;
        };

        self.push_edit(
            span.start,
            span.end,
            format!("if (({outer_source}) && ({inner_source})) {body_source}"),
            "Merged nested if statements using logical AND",
        );
    }

    // Existing rule: remove double negation from if conditions.
    fn add_double_negation(&mut self, statement: &IfStatement<'_>) {
        let Expression::UnaryExpression(outer) = &statement.test else {
            return;
        };

        if outer.operator != UnaryOperator::LogicalNot {
            return;
        }

        let Expression::UnaryExpression(inner) = &outer.argument else {
            return;
        };

        if inner.operator != UnaryOperator::LogicalNot {
            return;
        }

        if self.has_comments(outer.span.start, outer.span.end) {
            return;
        }

        let Some(replacement) =
            self.source_slice(inner.argument.span().start, inner.argument.span().end)
        else {
            return;
        };

        self.push_edit(
            outer.span.start,
            outer.span.end,
            replacement.to_string(),
            "Removed redundant double negation in if condition",
        );
    }

    // Existing rule: simplify strict boolean comparisons.
    // Phase 1: Simplify strict boolean comparisons.
    fn add_boolean_comparison(&mut self, statement: &IfStatement<'_>) {
        let Expression::BinaryExpression(binary) = &statement.test else {
            return;
        };

        let is_equality = binary.operator == BinaryOperator::StrictEquality;
        let is_inequality = binary.operator == BinaryOperator::StrictInequality;

        if !is_equality && !is_inequality {
            return;
        }

        let (operand, literal_value) = match (&binary.left, &binary.right) {
            (left, Expression::BooleanLiteral(boolean))
                if Self::is_known_boolean_expression(left) =>
            {
                (left, boolean.value)
            }
            (Expression::BooleanLiteral(boolean), right)
                if Self::is_known_boolean_expression(right) =>
            {
                (right, boolean.value)
            }
            _ => return,
        };

        if self.has_comments(binary.span.start, binary.span.end) {
            return;
        }

        let Some(operand_source) = self.source_slice(operand.span().start, operand.span().end)
        else {
            return;
        };

        let should_negate = if is_equality {
            !literal_value
        } else {
            literal_value
        };

        let replacement = if should_negate {
            format!("!({operand_source})")
        } else {
            format!("({operand_source})")
        };

        self.push_edit(
            binary.span.start,
            binary.span.end,
            replacement,
            "Simplified safe boolean comparison",
        );
    }

    fn is_known_boolean_expression(expression: &Expression<'_>) -> bool {
        matches!(
            expression,
            Expression::UnaryExpression(unary)
                if unary.operator == UnaryOperator::LogicalNot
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

    // Existing rule: simplify boolean return branches.
    // Phase 1: Simplify boolean return branches.
    fn add_boolean_branch_simplification(&mut self, statement: &IfStatement<'_>) {
        let Some(alternate) = statement.alternate.as_ref() else {
            return;
        };

        let Some(consequent_value) = Self::boolean_return_value(&statement.consequent) else {
            return;
        };

        let Some(alternate_value) = Self::boolean_return_value(alternate) else {
            return;
        };

        if consequent_value == alternate_value {
            return;
        }

        if self.has_comments(statement.span.start, statement.span.end) {
            return;
        }

        let Some(condition) =
            self.source_slice(statement.test.span().start, statement.test.span().end)
        else {
            return;
        };

        let replacement = match (consequent_value, alternate_value) {
            (true, false) => format!("return !!({condition});"),
            (false, true) => format!("return !({condition});"),
            _ => return,
        };

        self.push_edit(
            statement.span.start,
            statement.span.end,
            replacement,
            "Simplified boolean return branches",
        );
    }

    // Phase 2: simplify boolean conditional expressions.
    fn add_boolean_conditional(&mut self, expression: &oxc::ast::ast::ConditionalExpression<'_>) {
        let (consequent, alternate) = match (&expression.consequent, &expression.alternate) {
            (Expression::BooleanLiteral(consequent), Expression::BooleanLiteral(alternate)) => {
                (consequent.value, alternate.value)
            }
            _ => return,
        };

        if self.has_comments(expression.span.start, expression.span.end) {
            return;
        }

        let Some(condition) =
            self.source_slice(expression.test.span().start, expression.test.span().end)
        else {
            return;
        };

        let replacement = match (consequent, alternate) {
            (true, false) => format!("!!({condition})"),
            (false, true) => format!("!({condition})"),
            _ => return,
        };

        self.push_edit(
            expression.span.start,
            expression.span.end,
            replacement,
            "Simplified boolean conditional expression",
        );
    }

    // Phase 3: simplify empty blocks only in if branches.
    fn add_empty_if_blocks(&mut self, statement: &IfStatement<'_>) {
        if let Statement::BlockStatement(block) = &statement.consequent
            && block.body.is_empty()
            && !self.has_comments(block.span.start, block.span.end)
        {
            self.push_edit(
                block.span.start,
                block.span.end,
                ";".into(),
                "Simplified empty if block",
            );
        }

        if let Some(Statement::BlockStatement(block)) = &statement.alternate
            && block.body.is_empty()
            && !self.has_comments(block.span.start, block.span.end)
        {
            self.push_edit(
                block.span.start,
                block.span.end,
                ";".into(),
                "Simplified empty else block",
            );
        }
    }

    // Phase 3: Remove unnecessary blocks containing a single statement.
    fn add_single_statement_if_blocks(&mut self, statement: &IfStatement<'_>) {
        if let Statement::BlockStatement(block) = &statement.consequent {
            self.simplify_single_statement_block(block, "Removed unnecessary block from if branch");
        }

        if let Some(Statement::BlockStatement(block)) = &statement.alternate {
            self.simplify_single_statement_block(
                block,
                "Removed unnecessary block from else branch",
            );
        }
    }

    fn simplify_single_statement_block(
        &mut self,
        block: &oxc::ast::ast::BlockStatement<'_>,
        description: &str,
    ) {
        if block.body.len() != 1 || self.has_comments(block.span.start, block.span.end) {
            return;
        }

        let statement = &block.body[0];

        if !matches!(
            statement,
            Statement::ExpressionStatement(_)
                | Statement::ReturnStatement(_)
                | Statement::ThrowStatement(_)
        ) {
            return;
        }

        // Preserve higher-priority transformations already collected
        // for a parent or enclosing statement.
        let start = block.span.start as usize;
        let end = block.span.end as usize;

        let overlaps_existing = self
            .edits
            .iter()
            .any(|edit| start < edit.end && edit.start < end);

        if overlaps_existing {
            return;
        }

        let Some(replacement) =
            self.source_slice(block.body[0].span().start, block.body[0].span().end)
        else {
            return;
        };

        self.push_edit(
            block.span.start,
            block.span.end,
            replacement.to_string(),
            description,
        );
    }

    // Phase 4: Convert immutable let declarations to const.
    fn add_immutable_declaration(&mut self, declaration: &VariableDeclaration<'_>) {
        if self
            .immutable_declarations
            .contains(&(declaration.span.start as usize))
        {
            self.push_edit(
                declaration.span.start,
                declaration.span.start + 3,
                "const".into(),
                "Changed immutable let declaration to const",
            );
        }
    }

    // Phase 5: simplify safe literal-left logical expressions.
    fn add_logical_expression(&mut self, expression: &oxc::ast::ast::LogicalExpression<'_>) {
        let Expression::BooleanLiteral(boolean) = &expression.left else {
            return;
        };

        if self.has_comments(expression.span.start, expression.span.end) {
            return;
        }

        let replacement = match (expression.operator, boolean.value) {
            (LogicalOperator::And, true) | (LogicalOperator::Or, false) => {
                let Some(right) =
                    self.source_slice(expression.right.span().start, expression.right.span().end)
                else {
                    return;
                };

                format!("({right})")
            }
            (LogicalOperator::And, false) | (LogicalOperator::Or, true) => {
                boolean.value.to_string()
            }
            (LogicalOperator::Coalesce, _) => return,
        };

        self.push_edit(
            expression.span.start,
            expression.span.end,
            replacement,
            "Simplified redundant boolean logical expression",
        );
    }
}

impl<'a> VisitMut<'a> for SimplifyVisitor<'_> {
    fn visit_if_statement(&mut self, statement: &mut IfStatement<'a>) {
        self.add_nested_if(statement);
        self.add_double_negation(statement);
        self.add_boolean_comparison(statement);
        self.add_boolean_branch_simplification(statement);
        self.add_empty_if_blocks(statement);
        self.add_single_statement_if_blocks(statement);

        self.visit_statement(&mut statement.consequent);

        if let Some(alternate) = &mut statement.alternate
            && !matches!(alternate, Statement::IfStatement(_))
        {
            self.visit_statement(alternate);
        }
    }

    fn visit_conditional_expression(
        &mut self,
        expression: &mut oxc::ast::ast::ConditionalExpression<'a>,
    ) {
        self.add_boolean_conditional(expression);

        self.visit_expression(&mut expression.test);
        self.visit_expression(&mut expression.consequent);
        self.visit_expression(&mut expression.alternate);
    }

    fn visit_logical_expression(&mut self, expression: &mut oxc::ast::ast::LogicalExpression<'a>) {
        self.add_logical_expression(expression);

        self.visit_expression(&mut expression.left);
        self.visit_expression(&mut expression.right);
    }

    fn visit_variable_declaration(&mut self, declaration: &mut VariableDeclaration<'a>) {
        self.add_immutable_declaration(declaration);

        for declarator in &mut declaration.declarations {
            self.visit_variable_declarator(declarator);
        }
    }
}

fn classify_rule(
    description: &str,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    SafetyLevel,
) {
    match description {
        "Merged nested if statements using logical AND" => (
            "merge-nested-if",
            "Nested if statements merged",
            "Single-child nested conditionals add indentation without introducing an extra branch.",
            "Combine conditions with `&&` so short-circuit evaluation order stays identical.",
            SafetyLevel::Safe,
        ),
        "Removed redundant double negation in if condition" => (
            "remove-double-negation",
            "Redundant double negation removed",
            "An `if` statement already coerces its test expression to boolean, so `!!` adds visual noise.",
            "Use the inner expression directly inside the `if` condition.",
            SafetyLevel::Safe,
        ),
        "Simplified safe boolean comparison" => (
            "simplify-boolean-comparison",
            "Redundant boolean comparison simplified",
            "Comparing a known boolean expression to `true` or `false` adds indirection without clarifying type.",
            "Use the boolean expression directly (or negate it with `!`).",
            SafetyLevel::Safe,
        ),
        "Simplified boolean return branches" => (
            "simplify-boolean-return",
            "Boolean return branches simplified",
            "Returning `true` and `false` from opposite branches obscures that the function returns the coerced condition.",
            "Return `!!(condition)` or `!(condition)` directly to preserve boolean return type.",
            SafetyLevel::Safe,
        ),
        "Simplified boolean conditional expression" => (
            "simplify-boolean-ternary",
            "Boolean ternary expression simplified",
            "A ternary returning literal `true`/`false` duplicates boolean coercion.",
            "Replace with `!!(condition)` or `!(condition)` to preserve boolean output.",
            SafetyLevel::Safe,
        ),
        "Simplified empty if block" | "Simplified empty else block" => (
            "empty-if-block",
            "Empty conditional block replaced with semicolon",
            "Replacing `{}` with `;` shortens code but can hurt readability and conceal unintended no-op branches.",
            "Review whether this empty branch is intentional or should be removed along with its condition.",
            SafetyLevel::Review,
        ),
        "Removed unnecessary block from if branch"
        | "Removed unnecessary block from else branch" => (
            "single-statement-block",
            "Single-statement block braces removed",
            "Omitting braces reduces vertical lines but can make future edits error-prone and conflict with team style guides.",
            "Keep braces if your codebase enforces explicit blocks for safety and diff clarity.",
            SafetyLevel::Review,
        ),
        "Changed immutable let declaration to const" => (
            "let-to-const",
            "Immutable let changed to const",
            "Using `const` for bindings that are never reassigned communicates intent and prevents accidental reassignment.",
            "Declare non-reassigned bindings with `const`.",
            SafetyLevel::Safe,
        ),
        "Simplified redundant boolean logical expression" => (
            "simplify-logical-literal",
            "Logical expression with literal boolean simplified",
            "A leading `true`/`false` literal in `&&` or `||` fixes the short-circuit outcome statically.",
            "Replace with the effective operand or constant boolean value.",
            SafetyLevel::Safe,
        ),
        _ => (
            "ast-simplification",
            "AST simplification applied",
            "Reduces unnecessary syntactic complexity while preserving validated AST structure.",
            "Review the diff to verify the change matches your intent.",
            SafetyLevel::Review,
        ),
    }
}

pub(super) fn apply_detailed(
    source: &str,
    program: &mut Program<'_>,
    immutable_declarations: &HashSet<usize>,
) -> (String, Vec<AppliedTransformation>) {
    let mut visitor = SimplifyVisitor {
        source,
        immutable_declarations,
        edits: Vec::new(),
    };

    visitor.visit_program(program);

    let edits = visitor.edits;
    let non_overlapping: Vec<bool> = edits
        .iter()
        .enumerate()
        .map(|(index, edit)| {
            !edits.iter().enumerate().any(|(other_index, other)| {
                index != other_index && edit.start < other.end && other.start < edit.end
            })
        })
        .collect();

    let mut safe_edits: Vec<SourceEdit> = edits
        .into_iter()
        .zip(non_overlapping)
        .filter_map(|(edit, keep)| keep.then_some(edit))
        .collect();

    safe_edits.sort_unstable_by_key(|a| std::cmp::Reverse(a.start));

    let mut output = source.to_string();
    let mut transformations = Vec::with_capacity(safe_edits.len());

    for edit in safe_edits {
        if edit.start >= edit.end
            || edit.end > output.len()
            || !output.is_char_boundary(edit.start)
            || !output.is_char_boundary(edit.end)
        {
            continue;
        }

        output.replace_range(edit.start..edit.end, &edit.replacement);
        transformations.push(AppliedTransformation {
            start: edit.start,
            end: edit.end,
            rule: edit.rule.to_string(),
            title: edit.title.to_string(),
            description: edit.description,
            why_it_matters: edit.why_it_matters.to_string(),
            suggested_improvement: edit.suggested_improvement.to_string(),
            safety: edit.safety,
        });
    }

    transformations.sort_by_key(|item| (item.start, item.end));
    (output, transformations)
}

pub fn apply(
    source: &str,
    program: &mut Program<'_>,
    immutable_declarations: &HashSet<usize>,
) -> (String, Vec<String>) {
    let (output, detailed) = apply_detailed(source, program, immutable_declarations);
    let descriptions = detailed.into_iter().map(|item| item.description).collect();
    (output, descriptions)
}

#[cfg(test)]
#[path = "tests/rules.rs"]
mod tests;
