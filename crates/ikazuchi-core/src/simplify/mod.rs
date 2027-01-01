pub mod analysis;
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

use crate::error::AppError;

use self::result::{AnalysisFinding, SimplifyResult};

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

    // Parse and validate original source.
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

    // Build semantic information for safe transformations.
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

    let immutable_declarations =
        rules::collect_immutable_declarations(&program, semantic_result.semantic.scoping());

    // Release semantic borrow before inspecting/mutating AST.
    drop(semantic_result);

    // Collect read-only findings before applying edits so locations match original source.
    let starts = analysis::line_starts(content);
    let mut findings = analysis::collect_review_findings(content, &starts, &program);

    // Apply conservative AST transformations.
    let (transformed_code, applied_edits) =
        rules::apply_detailed(content, &mut program, &immutable_declarations);

    let transformations: Vec<String> = applied_edits
        .iter()
        .map(|edit| edit.description.clone())
        .collect();

    for (idx, edit) in applied_edits.into_iter().enumerate() {
        let location = analysis::span_to_location(content, &starts, edit.start, edit.end);
        findings.push(AnalysisFinding {
            id: format!("{}-{}-{}", edit.rule, location.line, idx),
            rule: edit.rule,
            title: edit.title,
            description: edit.description,
            why_it_matters: edit.why_it_matters,
            suggested_improvement: edit.suggested_improvement,
            safety: edit.safety,
            applied: true,
            location: Some(location),
        });
    }

    findings.sort_by_key(|item| {
        item.location
            .as_ref()
            .map(|loc| (loc.line, loc.column))
            .unwrap_or((usize::MAX, usize::MAX))
    });

    // Preserve original source verbatim when no transformations were applied.
    if transformations.is_empty() {
        let validation_summary = validation::build_validation_summary(false, true, true);
        let diff = Vec::new();

        return Ok(
            SimplifyResult::new(content.to_string(), content.to_string(), transformations)
                .with_analysis(findings, diff, validation_summary),
        );
    }

    // Parse and validate transformed output.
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

    // Validate semantic consistency of transformed output.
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

    // Generate readable output after all validation succeeds.
    let generated = Codegen::new()
        .with_options(CodegenOptions {
            minify: false,
            comments: CommentOptions::default(),
            ..CodegenOptions::default()
        })
        .build(&validated.program);

    let diff = analysis::compute_line_diff(content, &generated.code);
    let validation_summary = validation::build_validation_summary(true, true, true);

    Ok(
        SimplifyResult::new(content.to_string(), generated.code, transformations).with_analysis(
            findings,
            diff,
            validation_summary,
        ),
    )
}

#[cfg(test)]
#[path = "tests/pipeline.rs"]
mod tests;
