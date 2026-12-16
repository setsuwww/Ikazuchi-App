use crate::engine::optimizer::css::{CssOptions, optimize, optimize_with_options};

#[test]
fn minifies_css() {
    let input = "
        .container {
            color: red;
            margin: 0px;
        }
    ";

    let output = optimize(input).unwrap();

    assert!(output.len() < input.len());
    assert!(output.contains(".container"));
    assert!(output.contains("color"));
}

#[test]
fn handles_invalid_css_without_panicking() {
    let result = optimize(".container { color: ");

    let _ = result;
}

#[test]
fn can_disable_css_optimization() {
    let input = ".container { color: red; }";

    let output = optimize_with_options(
        input,
        CssOptions {
            optimize: false,
            minify: false,
        },
    )
    .unwrap();

    assert!(output.contains(".container"));
    assert!(output.contains("color"));
}

#[test]
fn can_minify_without_rule_optimization() {
    let input = ".container { color: red; }";

    let output = optimize_with_options(
        input,
        CssOptions {
            optimize: false,
            minify: true,
        },
    )
    .unwrap();

    assert!(output.len() < input.len());
}
