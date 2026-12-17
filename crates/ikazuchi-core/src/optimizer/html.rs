use crate::error::AppError;

pub fn optimize(content: &str) -> Result<String, AppError> {
    let mut config = minify_html::Cfg::new();

    // Preserve comments and template expressions.
    config.keep_comments = true;
    config.preserve_brace_template_syntax = true;
    config.preserve_chevron_percent_template_syntax = true;

    // Embedded languages are handled by their own optimizers.
    config.minify_css = false;
    config.minify_js = false;

    let output = minify_html::minify(content.as_bytes(), &config);

    String::from_utf8(output).map_err(|_| {
        AppError::new(
            "HTML_OUTPUT_ENCODING",
            "HTML optimizer produced invalid UTF-8 output.",
        )
    })
}
