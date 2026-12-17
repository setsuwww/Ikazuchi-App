use tree_sitter::Node;

use crate::{
    error::AppError,
    optimizer::{
        javascript,
        tree_sitter_utils::{apply_replacements, parse_source_tree, SourceReplacement},
    },
};

fn collect_frontmatter(
    node: Node<'_>,
    source: &str,
    replacements: &mut Vec<SourceReplacement>,
) -> Result<(), AppError> {
    if node.kind() == "frontmatter_js_block" {
        let start = node.start_byte();
        let end = node.end_byte();

        let content = source.get(start..end).ok_or_else(|| {
            AppError::new("ASTRO_INVALID_RANGE", "Invalid frontmatter source range.")
        })?;

        if !content.trim().is_empty() {
            let optimized = javascript::optimize(content, "ts")?;
            replacements.push(SourceReplacement {
                start,
                end,
                content: optimized,
            });
        }

        return Ok(());
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_frontmatter(child, source, replacements)?;
    }

    Ok(())
}

pub fn optimize(content: &str) -> Result<String, AppError> {
    let tree = parse_source_tree(
        content,
        tree_sitter_astro_next::LANGUAGE.into(),
        "Astro",
        "ASTRO_LANGUAGE_SETUP_FAILED",
        "ASTRO_PARSE_FAILED",
    )?;

    let mut replacements = Vec::new();
    collect_frontmatter(tree.root_node(), content, &mut replacements)?;

    Ok(apply_replacements(content, replacements))
}
