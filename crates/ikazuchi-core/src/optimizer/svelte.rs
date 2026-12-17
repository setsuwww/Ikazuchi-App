use tree_sitter::Node;

use crate::{
    error::AppError,
    optimizer::{
        css, javascript,
        tree_sitter_utils::{apply_replacements, parse_source_tree, SourceReplacement},
    },
};

fn find_raw_text(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() == "raw_text" {
        return Some(node);
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(found) = find_raw_text(child) {
            return Some(found);
        }
    }

    None
}

#[derive(Clone, Copy)]
enum BlockKind {
    Script,
    Style,
}

fn collect_replacements(
    node: Node<'_>,
    source: &str,
    replacements: &mut Vec<SourceReplacement>,
) -> Result<(), AppError> {
    let block_kind = match node.kind() {
        "script_element" => Some(BlockKind::Script),
        "style_element" => Some(BlockKind::Style),
        _ => None,
    };

    if let Some(block_kind) = block_kind {
        if let Some(raw_node) = find_raw_text(node) {
            let header = source
                .get(node.start_byte()..raw_node.start_byte())
                .ok_or_else(|| {
                    AppError::new("SVELTE_INVALID_RANGE", "Invalid Svelte block source range.")
                })?;

            let expected_header = match block_kind {
                BlockKind::Script => "<script>",
                BlockKind::Style => "<style>",
            };

            if header.trim() == expected_header {
                let start = raw_node.start_byte();
                let end = raw_node.end_byte();

                let block_content = source.get(start..end).ok_or_else(|| {
                    AppError::new(
                        "SVELTE_INVALID_RANGE",
                        "Invalid Svelte block content range.",
                    )
                })?;

                let optimized = match block_kind {
                    BlockKind::Script => javascript::optimize(block_content, "js")?,
                    BlockKind::Style => css::optimize(block_content)?,
                };

                replacements.push(SourceReplacement {
                    start,
                    end,
                    content: optimized,
                });
            }
        }

        return Ok(());
    }

    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_replacements(child, source, replacements)?;
    }

    Ok(())
}

pub fn optimize(content: &str) -> Result<String, AppError> {
    let tree = parse_source_tree(
        content,
        tree_sitter_svelte_ng::LANGUAGE.into(),
        "Svelte",
        "SVELTE_LANGUAGE_SETUP_FAILED",
        "SVELTE_PARSE_FAILED",
    )?;

    let mut replacements = Vec::new();
    collect_replacements(tree.root_node(), content, &mut replacements)?;

    Ok(apply_replacements(content, replacements))
}
