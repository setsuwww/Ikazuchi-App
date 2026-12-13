use lightningcss::stylesheet::{MinifyOptions, ParserOptions, PrinterOptions, StyleSheet};

use crate::engine::error::AppError;

pub fn optimize(content: &str) -> Result<String, AppError> {
    let mut stylesheet = StyleSheet::parse(content, ParserOptions::default()).map_err(|error| {
        AppError::new("CSS_PARSE_FAILED", format!("Failed to parse CSS: {error}"))
    })?;

    stylesheet
        .minify(MinifyOptions::default())
        .map_err(|error| {
            AppError::new(
                "CSS_MINIFY_FAILED",
                format!("Failed to minify CSS: {error}"),
            )
        })?;

    let result = stylesheet
        .to_css(PrinterOptions {
            minify: true,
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

        // Parser harus mengembalikan hasil atau error secara aman.
        // Tidak boleh panic.
        let _ = result;
    }
}
