use tree_sitter::{Language, Parser, Tree};

use crate::engine::error::AppError;

pub struct SourceReplacement {
    pub start: usize,
    pub end: usize,
    pub content: String,
}

pub fn parse_source_tree(
    content: &str,
    language: Language,
    lang_name: &str,
    setup_error_code: &str,
    parse_error_code: &str,
) -> Result<Tree, AppError> {
    let mut parser = Parser::new();

    parser.set_language(&language).map_err(|error| {
        AppError::new(
            setup_error_code,
            format!("Failed to initialize {lang_name} parser: {error}"),
        )
    })?;

    let tree = parser.parse(content, None).ok_or_else(|| {
        AppError::new(
            parse_error_code,
            format!("{lang_name} parser could not produce a syntax tree."),
        )
    })?;

    if tree.root_node().has_error() {
        return Err(AppError::new(
            parse_error_code,
            format!("{lang_name} source contains syntax errors. Optimization was cancelled."),
        ));
    }

    Ok(tree)
}

pub fn apply_replacements(content: &str, mut replacements: Vec<SourceReplacement>) -> String {
    if replacements.is_empty() {
        return content.to_string();
    }

    replacements.sort_unstable_by_key(|a| std::cmp::Reverse(a.start));

    let mut output = content.to_string();
    for replacement in replacements {
        output.replace_range(replacement.start..replacement.end, &replacement.content);
    }

    output
}
