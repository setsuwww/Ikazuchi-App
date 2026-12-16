use tree_sitter::Node;

use crate::engine::{
    error::AppError,
    optimizer::{
        javascript,
        tree_sitter_utils::{SourceReplacement, apply_replacements, parse_source_tree},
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_astro_document() {
        let input = r#"---
const title = "Ikazuchi";
---
<h1>{title}</h1>
"#;

        assert!(optimize(input).is_ok());
    }

    #[test]
    fn optimizes_frontmatter_javascript() {
        let input = r#"---
function greet() {
    console.log("Hello Astro");
}
---
<h1>Hello</h1>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("---"));
        assert!(output.contains("console.log"));
        assert!(output.len() < input.len());
    }

    #[test]
    fn preserves_frontmatter_delimiters() {
        let input = r#"---
const title = "Astro";
---
<div>{title}</div>
"#;

        let output = optimize(input).unwrap();

        assert!(output.starts_with("---"));
        assert!(output.contains("---"));
    }

    #[test]
    fn preserves_template_expressions() {
        let input = r#"---
const name = "Ikazuchi";
---
<h1>{name}</h1>
<p>{items.map((item) => <span>{item}</span>)}</p>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("{name}"));
        assert!(output.contains("items.map"));
        assert!(output.contains("<span>"));
    }

    #[test]
    fn preserves_astro_directives() {
        let input = r#"---
const title = "Ikazuchi";
---
<Widget client:load />
<div set:html={content}></div>
<img src="/logo.svg" alt="Logo" />
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("client:load"));
        assert!(output.contains("set:html"));
        assert!(output.contains("/logo.svg"));
    }

    #[test]
    fn preserves_style_blocks() {
        let input = r#"---
const title = "Astro";
---
<style>
.container {
    color: red;
    margin: 0px;
}
</style>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<style>"));
        assert!(output.contains(".container"));
        assert!(output.contains("color: red;"));
        assert!(output.contains("</style>"));
    }

    #[test]
    fn preserves_script_blocks() {
        let input = r#"---
const title = "Astro";
---
<script>
    console.log("Astro component");
</script>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<script>"));
        assert!(output.contains("console.log"));
        assert!(output.contains("</script>"));
    }

    #[test]
    fn supports_astro_without_frontmatter() {
        let input = r#"<main>
    <h1>Hello Astro</h1>
</main>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<main>"));
        assert!(output.contains("Hello Astro"));
    }

    #[test]
    fn preserves_empty_frontmatter() {
        let input = r#"---
---
<h1>Hello</h1>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<h1>Hello</h1>"));
    }
}
