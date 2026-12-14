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

struct SourceEdit {
    start: usize,
    end: usize,
    replacement: String,
    description: String,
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
        self.edits.push(SourceEdit {
            start: start as usize,
            end: end as usize,
            replacement,
            description: description.into(),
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

    fn return_argument<'a, 'b>(statement: &'a Statement<'b>) -> Option<&'a Expression<'b>> {
        let return_statement = match statement {
            Statement::ReturnStatement(return_statement) => return_statement,
            Statement::BlockStatement(block) if block.body.len() == 1 => match &block.body[0] {
                Statement::ReturnStatement(return_statement) => return_statement,
                _ => return None,
            },
            _ => return None,
        };

        return_statement.argument.as_ref()
    }

    // Existing rule: simplify boolean return branches.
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

    // Phase 1: simplify generic return branches.
    // Boolean branches are handled by the existing specialized rule above.
    fn add_generic_return_branch(&mut self, statement: &IfStatement<'_>) {
        let Some(alternate) = statement.alternate.as_ref() else {
            return;
        };

        let Some(consequent_value) = Self::return_argument(&statement.consequent) else {
            return;
        };

        let Some(alternate_value) = Self::return_argument(alternate) else {
            return;
        };

        // Keep the specialized boolean transformation.
        if matches!(consequent_value, Expression::BooleanLiteral(_))
            && matches!(alternate_value, Expression::BooleanLiteral(_))
        {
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

        let Some(consequent) =
            self.source_slice(consequent_value.span().start, consequent_value.span().end)
        else {
            return;
        };

        let Some(alternate) =
            self.source_slice(alternate_value.span().start, alternate_value.span().end)
        else {
            return;
        };

        self.push_edit(
            statement.span.start,
            statement.span.end,
            format!("return ({condition}) ? ({consequent}) : ({alternate});"),
            "Converted return branches into a conditional expression",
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
    // Function, loop, and standalone blocks are deliberately untouched.
    fn add_empty_if_blocks(&mut self, statement: &IfStatement<'_>) {
        if let Statement::BlockStatement(block) = &statement.consequent {
            if block.body.is_empty() && !self.has_comments(block.span.start, block.span.end) {
                self.push_edit(
                    block.span.start,
                    block.span.end,
                    ";".into(),
                    "Simplified empty if block",
                );
            }
        }

        if let Some(Statement::BlockStatement(block)) = &statement.alternate {
            if block.body.is_empty() && !self.has_comments(block.span.start, block.span.end) {
                self.push_edit(
                    block.span.start,
                    block.span.end,
                    ";".into(),
                    "Simplified empty else block",
                );
            }
        }
    }

    // Phase 4: convert let to const using resolved semantic references.
    // Conservative: only simple identifiers, all initialized, none mutated.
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
        self.add_generic_return_branch(statement);
        self.add_empty_if_blocks(statement);

        self.visit_statement(&mut statement.consequent);

        // Preserve the existing safety rule: do not simplify direct else-if branches.
        if let Some(alternate) = &mut statement.alternate {
            if !matches!(alternate, Statement::IfStatement(_)) {
                self.visit_statement(alternate);
            }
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

pub fn apply(
    source: &str,
    program: &mut Program<'_>,
    immutable_declarations: &HashSet<usize>,
) -> (String, Vec<String>) {
    let mut visitor = SimplifyVisitor {
        source,
        immutable_declarations,
        edits: Vec::new(),
    };

    visitor.visit_program(program);

    let edits = visitor.edits;
    let mut safe_edits = Vec::new();

    for (index, edit) in edits.iter().enumerate() {
        let overlaps = edits.iter().enumerate().any(|(other_index, other)| {
            index != other_index && edit.start < other.end && other.start < edit.end
        });

        if !overlaps {
            safe_edits.push(SourceEdit {
                start: edit.start,
                end: edit.end,
                replacement: edit.replacement.clone(),
                description: edit.description.clone(),
            });
        }
    }

    safe_edits.sort_by(|a, b| b.start.cmp(&a.start));

    let mut output = source.to_string();
    let mut transformations = Vec::new();

    for edit in safe_edits {
        if edit.start >= edit.end
            || edit.end > output.len()
            || !output.is_char_boundary(edit.start)
            || !output.is_char_boundary(edit.end)
        {
            continue;
        }

        output.replace_range(edit.start..edit.end, &edit.replacement);
        transformations.push(edit.description);
    }

    (output, transformations)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &str) -> (String, Vec<String>) {
        use oxc::{
            allocator::Allocator, parser::Parser, semantic::SemanticBuilder, span::SourceType,
        };
        use std::path::Path;

        let allocator = Allocator::default();
        let source_type = SourceType::from_path(Path::new("source.js")).unwrap();

        let parsed = Parser::new(&allocator, input, source_type).parse();

        assert!(!parsed.fatal_error);
        assert!(parsed.diagnostics.is_empty());

        let mut program = parsed.program;

        let semantic = SemanticBuilder::new().build(&program);

        assert!(
            semantic.diagnostics.is_empty(),
            "Semantic analysis failed: {:?}",
            semantic.diagnostics
        );

        let immutable_declarations =
            collect_immutable_declarations(&program, semantic.semantic.scoping());

        drop(semantic);

        apply(input, &mut program, &immutable_declarations)
    }

    #[test]
    fn removes_double_negation_from_if_condition() {
        let input = "if (!!isActive) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if (isActive) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_double_negation_outside_if() {
        let input = "const result = !!value;";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn merges_nested_if_statements() {
        let input = "if (isLoggedIn) { if (isAdmin) { showDashboard(); } }";

        let (output, transformations) = run(input);

        assert_eq!(
            output,
            "if ((isLoggedIn) && (isAdmin)) { showDashboard(); }"
        );

        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn does_not_merge_outer_if_with_else() {
        let input = "if (a) { if (b) { run(); } } else { fallback(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_merge_inner_if_with_else() {
        let input = "if (a) { if (b) { run(); } else { fallback(); } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_merge_block_with_multiple_statements() {
        let input = "if (a) { prepare(); if (b) { run(); } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_remove_comments() {
        let input = "if (a) { /* important */ if (b) { run(); } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn handles_multiple_nested_ifs() {
        let input = "
            if (first) {
                if (second) {
                    runFirst();
                }
            }

            if (third) {
                if (fourth) {
                    runSecond();
                }
            }
        ";

        let (output, transformations) = run(input);

        assert!(output.contains("(first) && (second)"));
        assert!(output.contains("(third) && (fourth)"));
        assert_eq!(transformations.len(), 2);
    }

    #[test]
    fn preserves_double_negation_inside_merged_candidate() {
        let input = "if (!!a) { if (b) { run(); } }";

        let (output, transformations) = run(input);

        assert!(output.contains("!!a"));
        assert!(transformations.is_empty());
    }

    #[test]
    fn simplifies_boolean_comparison_with_true() {
        let input = "if (!isActive === true) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if ((!isActive)) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_boolean_comparison_with_false() {
        let input = "if (!isActive === false) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if (!(!isActive)) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_boolean_inequality_with_true() {
        let input = "if (!isActive !== true) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if (!(!isActive)) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_boolean_inequality_with_false() {
        let input = "if (!isActive !== false) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if ((!isActive)) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_boolean_literal_on_left_side() {
        let input = "if (true === !isActive) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, "if ((!isActive)) { activate(); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_comparison_with_unknown_identifier() {
        let input = "if (condition === true) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn preserves_comparison_with_function_call() {
        let input = "if (getValue() === true) { activate(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn preserves_comparison_comments() {
        let input = "if (!active /* important */ === true) { run(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn preserves_loose_boolean_comparison() {
        let input = "if (!active == true) { run(); }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    // Boolean Branch Simplification

    #[test]
    fn simplifies_true_false_return_branches() {
        let input =
            "function check(active) { if (active) { return true; } else { return false; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, "function check(active) { return !!(active); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_false_true_return_branches() {
        let input =
            "function check(active) { if (active) { return false; } else { return true; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, "function check(active) { return !(active); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_condition_evaluation() {
        let input = "function check() { if (getActive()) { return true; } else { return false; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, "function check() { return !!(getActive()); }");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn does_not_simplify_without_else_branch() {
        let input = "function check(active) { if (active) { return true; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_simplify_non_boolean_return_values() {
        let input = "function check(active) { if (active) { return 1; } else { return 0; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_simplify_multiple_statements_in_branch() {
        let input =
            "function check(active) { if (active) { log(); return true; } else { return false; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_simplify_else_if_branch() {
        let input = "function check(active) { if (active) { return true; } else if (other) { return false; } else { return true; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn preserves_comments_in_boolean_branches() {
        let input = "function check(active) { if (active) { /* active */ return true; } else { return false; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn does_not_simplify_identical_return_branches() {
        let input = "function check(active) { if (active) { return true; } else { return true; } }";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn simplifies_boolean_branches_with_complex_condition() {
        let input = "function check(user) { if (user && user.active) { return true; } else { return false; } }";

        let (output, transformations) = run(input);

        assert_eq!(
            output,
            "function check(user) { return !!(user && user.active); }"
        );
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_generic_return_branches() {
        let input = r#"function choose(flag) {
            if (flag) { return "yes"; }
            else { return "no"; }
        }"#;

        let (output, transformations) = run(input);

        assert!(output.contains(r#"return (flag) ? ("yes") : ("no");"#));
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_boolean_conditional_expression() {
        let input = "const result = condition ? true : false;";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = !!(condition);");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_inverse_boolean_conditional_expression() {
        let input = "const result = condition ? false : true;";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = !(condition);");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_conditional_expression_with_identical_branches() {
        let input = "const result = condition ? true : true;";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn simplifies_empty_if_block() {
        let input = "if (ready) {}";

        let (output, transformations) = run(input);

        assert_eq!(output, "if (ready) ;");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn converts_unmutated_let_to_const() {
        let input = "let count = 1; console.log(count);";

        let (output, transformations) = run(input);

        assert_eq!(output, "const count = 1; console.log(count);");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_mutated_let_declaration() {
        let input = "let count = 1; count = 2;";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn preserves_let_without_initializer() {
        let input = "let count; count = 1;";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }

    #[test]
    fn simplifies_true_and_expression() {
        let input = "const result = true && getValue();";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = (getValue());");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_false_or_expression() {
        let input = "const result = false || getValue();";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = (getValue());");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_false_and_expression() {
        let input = "const result = false && getValue();";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = false;");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn simplifies_true_or_expression() {
        let input = "const result = true || getValue();";

        let (output, transformations) = run(input);

        assert_eq!(output, "const result = true;");
        assert_eq!(transformations.len(), 1);
    }

    #[test]
    fn preserves_logical_expression_with_comments() {
        let input = "const result = true /* important */ && getValue();";

        let (output, transformations) = run(input);

        assert_eq!(output, input);
        assert!(transformations.is_empty());
    }
}
