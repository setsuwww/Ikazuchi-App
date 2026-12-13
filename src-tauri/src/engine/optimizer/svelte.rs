use tree_sitter::{Node, Parser};

use crate::engine::{
    error::AppError,
    optimizer::{css, javascript},
};

struct Replacement {
    start: usize,
    end: usize,
    content: String,
}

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

fn collect_replacements(
    node: Node<'_>,
    source: &str,
    replacements: &mut Vec<Replacement>,
) -> Result<(), AppError> {
    let block_type = match node.kind() {
        "script_element" => Some("script"),
        "style_element" => Some("style"),
        _ => None,
    };

    if let Some(block_type) = block_type {
        if let Some(raw_node) = find_raw_text(node) {
            let header = source
                .get(node.start_byte()..raw_node.start_byte())
                .ok_or_else(|| {
                    AppError::new("SVELTE_INVALID_RANGE", "Invalid Svelte block source range.")
                })?;

            // Only optimize plain blocks without attributes.
            // Blocks with lang, src, module, or other attributes
            // are preserved to avoid changing their semantics.
            let expected_header = match block_type {
                "script" => "<script>",
                "style" => "<style>",
                _ => "",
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

                let optimized = match block_type {
                    "script" => javascript::optimize(block_content, "js")?,
                    "style" => css::optimize(block_content)?,
                    _ => block_content.to_string(),
                };

                replacements.push(Replacement {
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
    let mut parser = Parser::new();

    let language: tree_sitter::Language = tree_sitter_svelte_ng::LANGUAGE.into();

    parser.set_language(&language).map_err(|error| {
        AppError::new(
            "SVELTE_LANGUAGE_SETUP_FAILED",
            format!("Failed to initialize Svelte parser: {error}"),
        )
    })?;

    let tree = parser.parse(content, None).ok_or_else(|| {
        AppError::new(
            "SVELTE_PARSE_FAILED",
            "Svelte parser could not produce a syntax tree.",
        )
    })?;

    let root = tree.root_node();

    if root.has_error() {
        return Err(AppError::new(
            "SVELTE_PARSE_FAILED",
            "Svelte source contains syntax errors or unsupported syntax. Optimization was cancelled.",
        ));
    }

    let mut replacements = Vec::new();

    collect_replacements(root, content, &mut replacements)?;

    // Apply replacements backwards to preserve byte offsets.
    replacements.sort_by(|a, b| b.start.cmp(&a.start));

    let mut output = content.to_string();

    for replacement in replacements {
        output.replace_range(replacement.start..replacement.end, &replacement.content);
    }

    Ok(output)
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
