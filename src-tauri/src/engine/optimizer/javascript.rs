use std::path::Path;

use oxc::{
    allocator::Allocator,
    codegen::{Codegen, CodegenOptions},
    minifier::{Minifier, MinifierOptions},
    parser::Parser,
    span::SourceType,
};

use crate::engine::error::AppError;

pub fn optimize(content: &str, extension: &str) -> Result<String, AppError> {
    let extension = extension.to_lowercase();
    let virtual_path = Path::new("source").with_extension(&extension);

    let source_type = SourceType::from_path(&virtual_path).map_err(|error| {
        AppError::new(
            "JS_UNSUPPORTED_SOURCE_TYPE",
            format!("Unsupported JavaScript source type: {error}"),
        )
    })?;

    let allocator = Allocator::default();

    let parsed = Parser::new(&allocator, content, source_type).parse();

    if parsed.fatal_error || !parsed.diagnostics.is_empty() {
        let details = parsed
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        return Err(AppError::new(
            "JS_PARSE_FAILED",
            format!("JavaScript parsing failed:\n{details}"),
        ));
    }

    let mut program = parsed.program;

    let minifier_result =
        Minifier::new(MinifierOptions::default()).minify(&allocator, &mut program);

    let generated = Codegen::new()
        .with_options(CodegenOptions {
            minify: true,
            ..CodegenOptions::default()
        })
        .with_scoping(minifier_result.scoping)
        .with_private_member_mappings(minifier_result.class_private_mappings)
        .build(&program);

    Ok(generated.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minifies_javascript() {
        let input = r#"
            function greet(name) {
                const message = "Hello " + name;
                console.log(message);
            }

            greet("Ikazuchi");
        "#;

        let output = optimize(input, "js").unwrap();

        assert!(!output.is_empty());
        assert!(output.contains("console.log"));
        assert!(output.contains("greet"));
    }

    #[test]
    fn rejects_invalid_javascript() {
        let result = optimize("const = ;", "js");

        assert!(result.is_err());
    }

    #[test]
    fn supports_typescript() {
        let input = "const count: number = 10;";

        let output = optimize(input, "ts").unwrap();

        assert!(output.contains("count"));
    }
}
