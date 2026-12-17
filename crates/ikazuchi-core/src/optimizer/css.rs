use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};

use crate::error::AppError;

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
