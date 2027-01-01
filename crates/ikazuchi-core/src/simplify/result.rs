use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SafetyLevel {
    Safe,
    Review,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisFinding {
    pub id: String,
    pub rule: String,
    pub title: String,
    pub description: String,
    pub why_it_matters: String,
    pub suggested_improvement: String,
    pub safety: SafetyLevel,
    pub applied: bool,
    pub location: Option<SourceLocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiffLine {
    pub kind: String,
    pub original_line: Option<usize>,
    pub modified_line: Option<usize>,
    pub content: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationCheckStatus {
    Passed,
    Failed,
    NotRun,
    Unverified,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationCheck {
    pub name: String,
    pub category: String,
    pub status: ValidationCheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationSummary {
    pub syntax_valid: bool,
    pub semantic_valid: bool,
    pub checks: Vec<ValidationCheck>,
    pub unverified_assumptions: Vec<String>,
}

impl Default for ValidationSummary {
    fn default() -> Self {
        Self {
            syntax_valid: false,
            semantic_valid: false,
            checks: Vec::new(),
            unverified_assumptions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimplifyResult {
    pub success: bool,
    pub original_code: String,
    pub simplified_code: String,
    pub original_size: usize,
    pub simplified_size: usize,
    pub saved_bytes: isize,
    pub transformations: Vec<String>,
    pub findings: Vec<AnalysisFinding>,
    pub diff: Vec<DiffLine>,
    pub validation: ValidationSummary,
}

impl SimplifyResult {
    pub fn new(
        original_code: String,
        simplified_code: String,
        transformations: Vec<String>,
    ) -> Self {
        let original_size = original_code.len();
        let simplified_size = simplified_code.len();

        Self {
            success: true,
            original_code,
            simplified_code,
            original_size,
            simplified_size,
            saved_bytes: original_size as isize - simplified_size as isize,
            transformations,
            findings: Vec::new(),
            diff: Vec::new(),
            validation: ValidationSummary::default(),
        }
    }

    pub fn with_analysis(
        mut self,
        findings: Vec<AnalysisFinding>,
        diff: Vec<DiffLine>,
        validation: ValidationSummary,
    ) -> Self {
        self.findings = findings;
        self.diff = diff;
        self.validation = validation;
        self
    }
}
