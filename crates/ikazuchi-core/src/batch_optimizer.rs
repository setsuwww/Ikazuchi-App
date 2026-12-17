use std::sync::atomic::AtomicBool;

use crate::{
    batch_processor::{process_files_with_progress, BatchProcessOutput},
    error::AppError,
    optimizer::optimize,
};

pub use crate::batch_processor::{BatchFileResult, BatchOptimizationResult};

pub fn optimize_files_with_progress<F>(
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
            let result = optimize(content, extension)?;

            Ok(BatchProcessOutput {
                format: result.format,
                output: result.output,
                original_size: result.original_size,
                optimized_size: result.optimized_size,
                saved_bytes: result.saved_bytes,
                saved_percentage: result.saved_percentage,
            })
        },
        on_progress,
    )
}
