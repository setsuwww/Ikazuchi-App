pub mod astro;
pub mod css;
pub mod html;
pub mod javascript;
pub mod json;
pub mod result;
pub mod svelte;
pub mod tree_sitter_utils;
pub mod vue;

use crate::engine::{error::AppError, optimizer::result::OptimizationResult};

pub fn optimize(content: &str, extension: &str) -> Result<OptimizationResult, AppError> {
    let extension = extension.to_lowercase();

    let output = match extension.as_str() {
        "html" | "htm" => html::optimize(content)?,
        "css" => css::optimize(content)?,
        "json" => json::optimize(content)?,

        "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" => javascript::optimize(content, &extension)?,

        "vue" => vue::optimize(content)?,
        "astro" => astro::optimize(content)?,
        "svelte" => svelte::optimize(content)?,

        _ => {
            return Err(AppError::new(
                "UNSUPPORTED_FORMAT",
                format!("Optimization is not available for .{extension} yet."),
            ));
        }
    };

    Ok(OptimizationResult::new(output, content.len(), &extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsupported_extensions() {
        let result = optimize("hello", "txt");

        assert!(result.is_err());
    }

    #[test]
    fn returns_optimization_statistics() {
        let result = optimize(r#"{ "a": 1 }"#, "json").unwrap();

        assert_eq!(result.format, "json");
        assert!(result.optimized_size < result.original_size);
        assert!(result.saved_bytes > 0);
    }

    #[test]
    fn optimizes_astro_files() {
        let input = r#"---
const title = "Ikazuchi";
---
<h1>{title}</h1>
"#;

        let result = optimize(input, "astro").unwrap();

        assert_eq!(result.format, "astro");
        assert!(result.output.contains("<h1>{title}</h1>"));
    }

    #[test]
    fn optimizes_svelte_files() {
        let input = r#"
<script>
function greet() {
    console.log("Hello");
}
</script>
"#;

        let result = optimize(input, "svelte").unwrap();

        assert_eq!(result.format, "svelte");
        assert!(result.output.len() < input.len());
    }
}
