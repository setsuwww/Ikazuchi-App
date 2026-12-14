use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};

use crate::engine::error::AppError;

#[derive(Debug, Clone, Copy)]
pub struct CssOptions {
    pub optimize: bool,
    pub minify: bool,
}

impl Default for CssOptions {
    fn default() -> Self {
        Self {
            optimize: true,
            minify: true,
        }
    }
}

pub fn optimize(content: &str) -> Result<String, AppError> {
    optimize_with_options(content, CssOptions::default())
}

pub fn optimize_with_options(content: &str, options: CssOptions) -> Result<String, AppError> {
    let mut stylesheet = StyleSheet::parse(content, ParserOptions::default()).map_err(|error| {
        AppError::new("CSS_PARSE_FAILED", format!("Failed to parse CSS: {error}"))
    })?;

    if options.optimize {
        stylesheet
            .minify(MinifyOptions::default())
            .map_err(|error| {
                AppError::new(
                    "CSS_MINIFY_FAILED",
                    format!("Failed to optimize CSS: {error}"),
                )
            })?;
    }

    let result = stylesheet
        .to_css(PrinterOptions {
            minify: options.minify,
            ..PrinterOptions::default()
        })
        .map_err(|error| {
            AppError::new(
                "CSS_OUTPUT_FAILED",
                format!("Failed to generate CSS: {error}"),
            )
        })?;

    Ok(result.code)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
