use std::{borrow::Cow, path::Path};

use oxc::{
    allocator::Allocator,
    codegen::{Codegen, CodegenOptions, CommentOptions},
    minifier::{Minifier, MinifierOptions},
    parser::Parser,
    span::SourceType,
};

use crate::engine::error::AppError;

#[derive(Debug, Clone, Copy)]
pub struct JavaScriptOptions {
    pub compress: bool,
    pub mangle: bool,
    pub preserve_comments: bool,
}

impl Default for JavaScriptOptions {
    fn default() -> Self {
        Self {
            compress: true,
            mangle: true,
            preserve_comments: true,
        }
    }
}

pub fn optimize(content: &str, extension: &str) -> Result<String, AppError> {
    optimize_with_options(content, extension, JavaScriptOptions::default())
}

pub fn optimize_with_options(
    content: &str,
    extension: &str,
    options: JavaScriptOptions,
) -> Result<String, AppError> {
    let ext: Cow<'_, str> = if extension.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(extension.to_ascii_lowercase())
    } else {
        Cow::Borrowed(extension)
    };
    let virtual_path = Path::new("source").with_extension(ext.as_ref());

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

    let mut minifier_options = MinifierOptions::default();

    if !options.compress {
        minifier_options.compress = None;
    }

    if !options.mangle {
        minifier_options.mangle = None;
    }

    let minifier_result = Minifier::new(minifier_options).minify(&allocator, &mut program);

    let comments = if options.preserve_comments {
        CommentOptions::default()
    } else {
        CommentOptions::disabled()
    };

    let generated = Codegen::new()
        .with_options(CodegenOptions {
            minify: true,
            comments,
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

    #[test]
    fn disables_compression_and_mangling() {
        let input = "function calculateValue() { return 1 + 2; }";

        let output = optimize_with_options(
            input,
            "js",
            JavaScriptOptions {
                compress: false,
                mangle: false,
                preserve_comments: true,
            },
        )
        .unwrap();

        assert!(output.contains("calculateValue"));
    }

    #[test]
    fn can_disable_comment_preservation() {
        let input = "/* ordinary comment */ const value = 10;";

        let output = optimize_with_options(
            input,
            "js",
            JavaScriptOptions {
                compress: true,
                mangle: false,
                preserve_comments: false,
            },
        )
        .unwrap();

        assert!(!output.contains("ordinary comment"));
    }
}
