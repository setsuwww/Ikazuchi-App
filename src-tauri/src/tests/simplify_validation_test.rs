use oxc::span::SourceType;

use crate::engine::simplify::validation::validate_code;

#[test]
fn accepts_valid_javascript() {
    let result = validate_code("const value = 10; console.log(value);", SourceType::mjs());

    assert!(result.is_valid);
    assert!(!result.fatal_error);
    assert!(result.diagnostics.is_empty());
}

#[test]
fn accepts_valid_typescript() {
    let result = validate_code("const value: number = 10;", SourceType::ts());

    assert!(result.is_valid);
    assert!(result.diagnostics.is_empty());
}

#[test]
fn accepts_valid_jsx() {
    let result = validate_code("const element = <div>Hello</div>;", SourceType::jsx());

    assert!(result.is_valid);
    assert!(result.diagnostics.is_empty());
}

#[test]
fn accepts_valid_tsx() {
    let result = validate_code(
        "type Props = { title: string }; const App = (props: Props) => <h1>{props.title}</h1>;",
        SourceType::tsx(),
    );

    assert!(result.is_valid);
    assert!(result.diagnostics.is_empty());
}

#[test]
fn accepts_empty_source() {
    let result = validate_code("", SourceType::mjs());

    assert!(result.is_valid);
    assert!(result.diagnostics.is_empty());
}

#[test]
fn rejects_invalid_javascript() {
    let result = validate_code("const value = ;", SourceType::mjs());

    assert!(!result.is_valid);
    assert!(!result.diagnostics.is_empty());
}

#[test]
fn rejects_unclosed_block() {
    let result = validate_code("function calculate() { return 10;", SourceType::mjs());

    assert!(!result.is_valid);
    assert!(!result.diagnostics.is_empty());
}

#[test]
fn rejects_invalid_typescript() {
    let result = validate_code("const value: = 10;", SourceType::ts());

    assert!(!result.is_valid);
    assert!(!result.diagnostics.is_empty());
}

#[test]
fn validates_simplified_output() {
    let source = "if (!!isActive) { activate(); }";

    let output = "if (isActive) activate();";

    let source_result = validate_code(source, SourceType::mjs());
    let output_result = validate_code(output, SourceType::mjs());

    assert!(source_result.is_valid);
    assert!(output_result.is_valid);
}
