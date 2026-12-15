use super::*;
use crate::engine::simplify::validation::validate_code;
use oxc::span::SourceType;

// Phase 7.1: Test successful JavaScript simplification.
#[test]
fn simplifies_valid_javascript() {
    let source = "if (!!isActive) { activate(); }";

    let result = simplify(source, "js").unwrap();

    assert!(result.success);
    assert_eq!(result.original_code, source);
    assert!(!result.simplified_code.is_empty());
    assert!(!result.transformations.is_empty());

    let validation = validate_code(&result.simplified_code, SourceType::mjs());
    assert!(validation.is_valid);
}

// Phase 7.2: Test TypeScript pipeline.
#[test]
fn simplifies_valid_typescript() {
    let source = "const value: number = 10;";

    let result = simplify(source, "ts").unwrap();

    assert!(result.success);
    assert_eq!(result.original_code, source);

    let validation = validate_code(&result.simplified_code, SourceType::ts());
    assert!(validation.is_valid);
}

// Phase 7.3: Test JSX pipeline.
#[test]
fn simplifies_valid_jsx() {
    let source = "const element = <div>Hello</div>;";

    let result = simplify(source, "jsx").unwrap();

    assert!(result.success);

    let validation = validate_code(&result.simplified_code, SourceType::jsx());
    assert!(validation.is_valid);
}

// Phase 7.4: Test TSX pipeline.
#[test]
fn simplifies_valid_tsx() {
    let source =
        "type Props = { title: string }; const App = (props: Props) => <h1>{props.title}</h1>;";

    let result = simplify(source, "tsx").unwrap();

    assert!(result.success);

    let validation = validate_code(&result.simplified_code, SourceType::tsx());
    assert!(validation.is_valid);
}

// Phase 7.5: Reject empty source.
#[test]
fn rejects_empty_source() {
    let result = simplify("", "js");

    assert!(result.is_err());
}

// Phase 7.6: Reject whitespace-only source.
#[test]
fn rejects_whitespace_source() {
    let result = simplify("   \n\t  ", "js");

    assert!(result.is_err());
}

// Phase 7.7: Reject unsupported extensions.
#[test]
fn rejects_unsupported_extension() {
    let result = simplify("const value = 10;", "unknown");

    assert!(result.is_err());
}

// Phase 7.8: Reject invalid JavaScript.
#[test]
fn rejects_invalid_javascript() {
    let result = simplify("const value = ;", "js");

    assert!(result.is_err());
}

// Phase 7.9: Reject invalid TypeScript.
#[test]
fn rejects_invalid_typescript() {
    let result = simplify("const value: = 10;", "ts");

    assert!(result.is_err());
}

// Phase 7.10: Preserve source when no transformation is necessary.
#[test]
fn handles_source_without_transformations() {
    let source = "const value = 10;";

    let result = simplify(source, "js").unwrap();

    assert!(result.success);
    assert_eq!(result.original_code, source);
    assert!(result.transformations.is_empty());

    let validation = validate_code(&result.simplified_code, SourceType::mjs());
    assert!(validation.is_valid);
}

// Phase 7.11: Verify result size metadata.
#[test]
fn calculates_result_sizes() {
    let source = "if (!!isActive) { activate(); }";

    let result = simplify(source, "js").unwrap();

    assert_eq!(result.original_size, source.len());
    assert_eq!(result.simplified_size, result.simplified_code.len());
    assert_eq!(
        result.saved_bytes,
        result.original_size as isize - result.simplified_size as isize
    );
}
