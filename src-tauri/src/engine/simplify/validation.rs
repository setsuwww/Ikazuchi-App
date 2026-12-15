use oxc::{allocator::Allocator, parser::Parser, span::SourceType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationResult {
    pub is_valid: bool,
    pub fatal_error: bool,
    pub diagnostics: Vec<String>,
}

// Phase 6: Build validation result from parser diagnostics.
pub fn validate_diagnostics(fatal_error: bool, diagnostics: Vec<String>) -> ValidationResult {
    let is_valid = !fatal_error && diagnostics.is_empty();

    ValidationResult {
        is_valid,
        fatal_error,
        diagnostics,
    }
}

// Phase 6: Validate source code syntax.
#[allow(unused)]
pub fn validate_code(source: &str, source_type: SourceType) -> ValidationResult {
    let allocator = Allocator::default();
    let parsed = Parser::new(&allocator, source, source_type).parse();

    validate_diagnostics(
        parsed.fatal_error,
        parsed.diagnostics.iter().map(ToString::to_string).collect(),
    )
}

#[cfg(test)]
#[path = "tests/validation.rs"]
mod tests;
