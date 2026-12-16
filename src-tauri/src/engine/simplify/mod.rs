pub mod result;
pub mod rules;
pub mod validation;

use std::{borrow::Cow, path::Path};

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

    let trimmed = extension.trim().trim_start_matches('.');
    let ext: Cow<'_, str> = if trimmed.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(trimmed.to_ascii_lowercase())
    } else {
        Cow::Borrowed(trimmed)
    };
    let virtual_path = Path::new("source").with_extension(ext.as_ref());

    let source_type = SourceType::from_path(&virtual_path).map_err(|error| {
        AppError::new(
            "SIMPLIFY_UNSUPPORTED_SOURCE_TYPE",
            format!("Unsupported source type: {error}"),
        )
    })?;

    let allocator = Allocator::default();

    // Phase 6.1: Parse and validate original source.
    let parsed = Parser::new(&allocator, content, source_type).parse();

    let source_validation = validation::validate_diagnostics(
        parsed.fatal_error,
        parsed.diagnostics.iter().map(ToString::to_string).collect(),
    );

    if !source_validation.is_valid {
        let details = source_validation.diagnostics.join("\n");

        return Err(AppError::new(
            "SIMPLIFY_PARSE_FAILED",
            format!("Source parsing failed:\n{details}"),
        ));
    }

    let mut program = parsed.program;

    // Phase 6.2: Build semantic information for safe transformations.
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

    // Phases 1–5: Apply conservative AST transformations.
    let immutable_declarations =
        rules::collect_immutable_declarations(&program, semantic_result.semantic.scoping());

    // Release semantic borrow before continuing.
    drop(semantic_result);

    let (transformed_code, transformations) =
        rules::apply(content, &mut program, &immutable_declarations);

    // Phase 6.3: Parse and validate transformed output.
    let validated = Parser::new(&allocator, &transformed_code, source_type).parse();

    let output_validation = validation::validate_diagnostics(
        validated.fatal_error,
        validated
            .diagnostics
            .iter()
            .map(ToString::to_string)
            .collect(),
    );

    if !output_validation.is_valid {
        let details = output_validation.diagnostics.join("\n");

        return Err(AppError::new(
            "SIMPLIFY_VALIDATION_FAILED",
            format!(
                "Transformed source failed validation. Original source was preserved:\n{details}"
            ),
        ));
    }

    // Phase 6.4: Validate semantic consistency of transformed output.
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

    // Phase 6.5: Generate readable output after all validation succeeds.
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

#[cfg(test)]
#[path = "tests/pipeline.rs"]
mod tests;
