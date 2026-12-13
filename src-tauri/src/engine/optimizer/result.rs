use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct OptimizationResult {
    pub output: String,
    pub original_size: u64,
    pub optimized_size: u64,
    pub saved_bytes: u64,
    pub saved_percentage: f64,
    pub format: String,
}

impl OptimizationResult {
    pub fn new(output: String, original_size: usize, format: &str) -> Self {
        let optimized_size = output.len();
        let saved_bytes = original_size.saturating_sub(optimized_size);

        let saved_percentage = if original_size == 0 {
            0.0
        } else {
            saved_bytes as f64 / original_size as f64 * 100.0
        };

        Self {
            output,
            original_size: original_size as u64,
            optimized_size: optimized_size as u64,
            saved_bytes: saved_bytes as u64,
            saved_percentage,
            format: format.to_string(),
        }
    }
}
