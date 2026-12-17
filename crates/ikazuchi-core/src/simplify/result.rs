use serde::Serialize;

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
        }
    }
}
