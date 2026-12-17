use std::sync::atomic::AtomicBool;

use crate::{
    batch_processor::{process_files_with_progress, BatchProcessOutput},
    error::AppError,
    simplify::simplify,
};

pub use crate::batch_processor::{BatchFileResult, BatchOptimizationResult};

pub fn simplify_files_with_progress<F>(
    paths: &[String],
    output_dir: Option<&str>,
    source_root: Option<&str>,
    output_mode: &str,
    max_size_mb: u64,
    cancellation: &AtomicBool,
    on_progress: F,
) -> Result<BatchOptimizationResult, AppError>
where
    F: FnMut(usize, usize, &BatchFileResult),
{
    process_files_with_progress(
        paths,
        output_dir,
        source_root,
        output_mode,
        max_size_mb,
        cancellation,
        |content, extension| {
            let result = simplify(content, extension)?;

            let saved_bytes = result.saved_bytes.max(0) as u64;

            let saved_percentage = if result.original_size == 0 {
                0.0
            } else {
                saved_bytes as f64 / result.original_size as f64 * 100.0
            };

            Ok(BatchProcessOutput {
                format: extension.to_string(),
                output: result.simplified_code,
                original_size: result.original_size as u64,
                optimized_size: result.simplified_size as u64,
                saved_bytes,
                saved_percentage,
            })
        },
        on_progress,
    )
}
