use std::path::Path;

use oxc::{allocator::Allocator, parser::Parser, semantic::SemanticBuilder, span::SourceType};

use crate::engine::simplify::rules::{apply, collect_immutable_declarations};

fn run(input: &str) -> (String, Vec<String>) {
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

    assert_eq!(output, "if (isActive) activate();");
    assert_eq!(transformations.len(), 2);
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

    assert_eq!(output, "if (a) { if (b) run(); } else fallback();");
    assert_eq!(transformations.len(), 2);
}

#[test]
fn does_not_merge_inner_if_with_else() {
    let input = "if (a) { if (b) { run(); } else { fallback(); } }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (a) { if (b) run(); else fallback(); }");
    assert_eq!(transformations.len(), 2);
}

#[test]
fn does_not_merge_block_with_multiple_statements() {
    let input = "if (a) { prepare(); if (b) { run(); } }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (a) { prepare(); if (b) run(); }");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn does_not_remove_comments() {
    let input = "if (a) { /* important */ if (b) { run(); } }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (a) { /* important */ if (b) run(); }");
    assert_eq!(transformations.len(), 1);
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
    let input = "if (!isActive === true) activate();";

    let (output, transformations) = run(input);

    assert_eq!(output, "if ((!isActive)) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_boolean_comparison_with_false() {
    let input = "if (!isActive === false) activate();";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (!(!isActive)) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_boolean_inequality_with_true() {
    let input = "if (!isActive !== true) activate();";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (!(!isActive)) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_boolean_inequality_with_false() {
    let input = "if (!isActive !== false) activate();";

    let (output, transformations) = run(input);

    assert_eq!(output, "if ((!isActive)) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_boolean_literal_on_left_side() {
    let input = "if (true === !isActive) activate();";

    let (output, transformations) = run(input);

    assert_eq!(output, "if ((!isActive)) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_comparison_with_unknown_identifier() {
    let input = "if (condition === true) { activate(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (condition === true) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_comparison_with_function_call() {
    let input = "if (getValue() === true) { activate(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (getValue() === true) activate();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_comparison_comments() {
    let input = "if (!active /* important */ === true) { run(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (!active /* important */ === true) run();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_loose_boolean_comparison() {
    let input = "if (!active == true) { run(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (!active == true) run();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_true_false_return_branches() {
    let input = "function check(active) { if (active) { return true; } else { return false; } }";

    let (output, transformations) = run(input);

    assert_eq!(output, "function check(active) { return !!(active); }");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_false_true_return_branches() {
    let input = "function check(active) { if (active) { return false; } else { return true; } }";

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

    assert_eq!(
        output,
        "function check(active) { if (active) return true; }"
    );
    assert_eq!(transformations.len(), 1);
}

#[test]
fn does_not_simplify_non_boolean_return_values() {
    let input = "function check(active) { if (active) { return 1; } else { return 0; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(active) { if (active) return 1; else return 0; }"
    );
    assert_eq!(transformations.len(), 2);
}

#[test]
fn does_not_simplify_multiple_statements_in_branch() {
    let input =
        "function check(active) { if (active) { log(); return true; } else { return false; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(active) { if (active) { log(); return true; } else return false; }"
    );
    assert_eq!(transformations.len(), 1);
}

#[test]
fn does_not_simplify_else_if_branch() {
    let input = "function check(active) { if (active) { return true; } else if (other) { return false; } else { return true; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(active) { if (active) return true; else if (other) { return false; } else { return true; } }"
    );
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_comments_in_boolean_branches() {
    let input = "function check(active) { if (active) { /* active */ return true; } else { return false; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(active) { if (active) { /* active */ return true; } else return false; }"
    );
    assert_eq!(transformations.len(), 1);
}

#[test]
fn does_not_simplify_identical_return_branches() {
    let input = "function check(active) { if (active) { return true; } else { return true; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(active) { if (active) return true; else return true; }"
    );
    assert_eq!(transformations.len(), 2);
}

#[test]
fn simplifies_boolean_branches_with_complex_condition() {
    let input =
        "function check(user) { if (user && user.active) { return true; } else { return false; } }";

    let (output, transformations) = run(input);

    assert_eq!(
        output,
        "function check(user) { return !!(user && user.active); }"
    );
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
fn simplifies_single_expression_statement_if_block() {
    let input = "if (ready) { run(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (ready) run();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_single_expression_statement_else_block() {
    let input = "if (ready) run(); else { stop(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (ready) run(); else stop();");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_both_if_and_else_blocks() {
    let input = "if (ready) { run(); } else { stop(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (ready) run(); else stop();");
    assert_eq!(transformations.len(), 2);
}

#[test]
fn simplifies_single_return_statement_block() {
    let input = "function check() { if (ready) { return true; } }";

    let (output, transformations) = run(input);

    assert_eq!(output, "function check() { if (ready) return true; }");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn simplifies_single_throw_statement_block() {
    let input = "if (!ready) { throw new Error('Not ready'); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (!ready) throw new Error('Not ready');");
    assert_eq!(transformations.len(), 1);
}

#[test]
fn preserves_single_statement_block_with_comments() {
    let input = "if (ready) { /* important */ run(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, input);
    assert!(transformations.is_empty());
}

#[test]
fn preserves_block_with_multiple_statements() {
    let input = "if (ready) { run(); stop(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, input);
    assert!(transformations.is_empty());
}

#[test]
fn preserves_block_with_variable_declaration() {
    let input = "if (ready) { const value = getValue(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, input);
    assert!(transformations.is_empty());
}

#[test]
fn preserves_block_with_nested_if() {
    let input = "if (ready) { if (active) run(); else stop(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, input);
    assert!(transformations.is_empty());
}

#[test]
fn preserves_else_if_structure() {
    let input = "if (first) { run(); } else if (second) { stop(); }";

    let (output, transformations) = run(input);

    assert_eq!(output, "if (first) run(); else if (second) { stop(); }");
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
