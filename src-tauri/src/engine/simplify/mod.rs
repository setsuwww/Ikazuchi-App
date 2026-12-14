pub mod result;
pub mod rules;

use std::path::Path;

use oxc::{
    allocator::Allocator,
    codegen::{Codegen, CodegenOptions, CommentOptions},
    parser::Parser,
    semantic::SemanticBuilder,
    span::SourceType,
};

use crate::engine::error::AppError;

use self::result::SimplifyResult;

pub fn simplify(content: &str, extension: &str) -> Result<SimplifyResult, AppError> {
    if content.trim().is_empty() {
        return Err(AppError::new(
            "SIMPLIFY_EMPTY_SOURCE",
            "Source code cannot be empty.",
        ));
    }

    let extension = extension.trim().trim_start_matches('.').to_lowercase();
    let virtual_path = Path::new("source").with_extension(&extension);

    let source_type = SourceType::from_path(&virtual_path).map_err(|error| {
        AppError::new(
            "SIMPLIFY_UNSUPPORTED_SOURCE_TYPE",
            format!("Unsupported source type: {error}"),
        )
    })?;

    let allocator = Allocator::default();

    // Phase 6.1: parse the original source.
    let parsed = Parser::new(&allocator, content, source_type).parse();

    if parsed.fatal_error || !parsed.diagnostics.is_empty() {
        let details = parsed
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        return Err(AppError::new(
            "SIMPLIFY_PARSE_FAILED",
            format!("Source parsing failed:\n{details}"),
        ));
    }

    let mut program = parsed.program;

    // Phase 6.2: build semantic information for safe transformations.
    let semantic_result = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&program);

    if !semantic_result.diagnostics.is_empty() {
        let details = semantic_result
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        return Err(AppError::new(
            "SIMPLIFY_SEMANTIC_FAILED",
            format!("Semantic analysis failed:\n{details}"),
        ));
    }

    // Phases 1–5: apply conservative AST transformations.
    let immutable_declarations =
        rules::collect_immutable_declarations(&program, semantic_result.semantic.scoping());

    // Release the semantic borrow before mutating the AST.
    drop(semantic_result);

    let (transformed_code, transformations) =
        rules::apply(content, &mut program, &immutable_declarations);

    // Phase 6.3: parse transformed output again.
    let validated = Parser::new(&allocator, &transformed_code, source_type).parse();

    if validated.fatal_error || !validated.diagnostics.is_empty() {
        let details = validated
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        return Err(AppError::new(
            "SIMPLIFY_VALIDATION_FAILED",
            format!(
                "Transformed source failed validation. Original source was preserved:\n{details}"
            ),
        ));
    }

    // Phase 6.4: validate semantic consistency of transformed output.
    let validation_semantic = SemanticBuilder::new()
        .with_check_syntax_error(true)
        .build(&validated.program);

    if !validation_semantic.diagnostics.is_empty() {
        let details = validation_semantic
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.to_string())
            .collect::<Vec<_>>()
            .join("\n");

        return Err(AppError::new(
            "SIMPLIFY_SEMANTIC_VALIDATION_FAILED",
            format!(
                "Transformed source failed semantic validation. Original source was preserved:\n{details}"
            ),
        ));
    }

    // Generate readable output only after all validation succeeds.
    let generated = Codegen::new()
        .with_options(CodegenOptions {
            minify: false,
            comments: CommentOptions::default(),
            ..CodegenOptions::default()
        })
        .build(&validated.program);

    Ok(SimplifyResult::new(
        content.to_string(),
        generated.code,
        transformations,
    ))
}
