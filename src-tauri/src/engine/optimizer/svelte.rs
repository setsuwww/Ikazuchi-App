use tree_sitter::Node;

use crate::engine::{
    error::AppError,
    optimizer::{
        css, javascript,
        tree_sitter_utils::{SourceReplacement, apply_replacements, parse_source_tree},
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_svelte_component() {
        let input = r#"
<script>
    let count = 0;
</script>

<button>{count}</button>
"#;

        assert!(optimize(input).is_ok());
    }

    #[test]
    fn optimizes_svelte_javascript() {
        let input = r#"
<script>
function greet() {
    console.log("Hello Svelte");
}
</script>

<h1>Hello</h1>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<script>"));
        assert!(output.contains("console.log"));
        assert!(output.len() < input.len());
    }

    #[test]
    fn optimizes_svelte_css() {
        let input = r#"
<style>
.container {
    color: red;
    margin: 0px;
}
</style>

<div class="container">Hello</div>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<style>"));
        assert!(output.contains("color:red"));
        assert!(output.contains("</style>"));
    }

    #[test]
    fn preserves_svelte_template_expressions() {
        let input = r#"
<script>
let name = "Ikazuchi";
</script>

<h1>Hello {name}</h1>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("{name}"));
        assert!(output.contains("<h1>"));
    }

    #[test]
    fn preserves_svelte_control_flow() {
        let input = r#"
<script>
let visible = true;
let items = ["HTML", "CSS"];
</script>

{#if visible}
    {#each items as item}
        <p>{item}</p>
    {/each}
{:else}
    <p>Hidden</p>
{/if}
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("{#if"));
        assert!(output.contains("{#each"));
        assert!(output.contains("{/each}"));
        assert!(output.contains("{/if}"));
    }

    #[test]
    fn preserves_svelte_reactivity() {
        let input = r#"
<script>
let count = $state(0);
let doubled = $derived(count * 2);
</script>

<button onclick={() => count++}>
    {doubled}
</button>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("$state"));
        assert!(output.contains("$derived"));
        assert!(output.contains("onclick"));
    }

    #[test]
    fn preserves_script_attributes() {
        let input = r#"
<script lang="ts">
let count: number = 0;
</script>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains(r#"lang="ts""#));
        assert!(output.contains("count: number"));
    }

    #[test]
    fn preserves_style_attributes() {
        let input = r#"
<style global>
.container {
    color: red;
}
</style>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<style global>"));
        assert!(output.contains("color: red;"));
    }

    #[test]
    fn preserves_empty_component() {
        let input = "";

        let output = optimize(input).unwrap();

        assert_eq!(output, input);
    }
}
