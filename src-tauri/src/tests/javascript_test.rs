use crate::engine::optimizer::javascript::{JavaScriptOptions, optimize, optimize_with_options};

#[test]
fn minifies_javascript() {
    let input = r#"
        function greet(name) {
            const message = "Hello " + name;
            console.log(message);
        }

        greet("Ikazuchi");
    "#;

    let output = optimize(input, "js").unwrap();

    assert!(!output.is_empty());
    assert!(output.contains("console.log"));
    assert!(output.contains("greet"));
}

#[test]
fn rejects_invalid_javascript() {
    let result = optimize("const = ;", "js");

    assert!(result.is_err());
}

#[test]
fn supports_typescript() {
    let input = "const count: number = 10;";

    let output = optimize(input, "ts").unwrap();

    assert!(output.contains("count"));
}

#[test]
fn disables_compression_and_mangling() {
    let input = "function calculateValue() { return 1 + 2; }";

    let output = optimize_with_options(
        input,
        "js",
        JavaScriptOptions {
            compress: false,
            mangle: false,
            preserve_comments: true,
        },
    )
    .unwrap();

    assert!(output.contains("calculateValue"));
}

#[test]
fn can_disable_comment_preservation() {
    let input = "/* ordinary comment */ const value = 10;";

    let output = optimize_with_options(
        input,
        "js",
        JavaScriptOptions {
            compress: true,
            mangle: false,
            preserve_comments: false,
        },
    )
    .unwrap();

    assert!(!output.contains("ordinary comment"));
}
