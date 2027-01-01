use oxc::{allocator::Allocator, parser::Parser, span::SourceType};

use super::result::{ValidationCheck, ValidationCheckStatus, ValidationSummary};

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

pub fn build_validation_summary(
    has_edits: bool,
    output_syntax_valid: bool,
    output_semantic_valid: bool,
) -> ValidationSummary {
    let output_syntax_check = if !has_edits {
        ValidationCheck {
            name: "Transformed syntax parse".to_string(),
            category: "syntax".to_string(),
            status: ValidationCheckStatus::NotRun,
            detail: "No transformations were applied; original source was preserved verbatim."
                .to_string(),
        }
    } else if output_syntax_valid {
        ValidationCheck {
            name: "Transformed syntax parse".to_string(),
            category: "syntax".to_string(),
            status: ValidationCheckStatus::Passed,
            detail: "Output parsed cleanly with OXC without fatal errors or diagnostics."
                .to_string(),
        }
    } else {
        ValidationCheck {
            name: "Transformed syntax parse".to_string(),
            category: "syntax".to_string(),
            status: ValidationCheckStatus::Failed,
            detail: "Output failed syntax parsing.".to_string(),
        }
    };

    let output_semantic_check = if !has_edits {
        ValidationCheck {
            name: "Transformed semantic analysis".to_string(),
            category: "structural".to_string(),
            status: ValidationCheckStatus::NotRun,
            detail: "No transformations were applied; original semantic checks passed.".to_string(),
        }
    } else if output_semantic_valid {
        ValidationCheck {
            name: "Transformed semantic analysis".to_string(),
            category: "structural".to_string(),
            status: ValidationCheckStatus::Passed,
            detail: "OXC semantic builder reported no syntax/scoping diagnostics on the output."
                .to_string(),
        }
    } else {
        ValidationCheck {
            name: "Transformed semantic analysis".to_string(),
            category: "structural".to_string(),
            status: ValidationCheckStatus::Failed,
            detail: "OXC semantic builder reported diagnostics on the output.".to_string(),
        }
    };

    let checks = vec![
        ValidationCheck {
            name: "Original syntax parse".to_string(),
            category: "syntax".to_string(),
            status: ValidationCheckStatus::Passed,
            detail: "Input parsed cleanly with OXC.".to_string(),
        },
        ValidationCheck {
            name: "Original semantic analysis".to_string(),
            category: "structural".to_string(),
            status: ValidationCheckStatus::Passed,
            detail: "OXC semantic builder reported no syntax/scoping diagnostics on the input."
                .to_string(),
        },
        output_syntax_check,
        output_semantic_check,
        ValidationCheck {
            name: "Test execution".to_string(),
            category: "tests".to_string(),
            status: ValidationCheckStatus::NotRun,
            detail:
                "No isolated test runner is configured. User source code is never executed automatically."
                    .to_string(),
        },
        ValidationCheck {
            name: "Runtime behavioral comparison".to_string(),
            category: "behavioral".to_string(),
            status: ValidationCheckStatus::Unverified,
            detail:
                "Static parsing and semantic checks cannot guarantee identical runtime behavior across arbitrary inputs or side effects."
                    .to_string(),
        },
    ];

    let unverified_assumptions = vec![
        "Dynamic runtime types, getters, Proxies, and external module contracts are not evaluated."
            .to_string(),
        "Project test suites are not executed automatically; run your own tests before accepting changes."
            .to_string(),
    ];

    ValidationSummary {
        syntax_valid: if has_edits { output_syntax_valid } else { true },
        semantic_valid: if has_edits {
            output_semantic_valid
        } else {
            true
        },
        checks,
        unverified_assumptions,
    }
}

#[cfg(test)]
#[path = "tests/validation.rs"]
mod tests;
