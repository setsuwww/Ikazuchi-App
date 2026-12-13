use crate::engine::{
    error::AppError,
    file_reader::read_text_file,
    optimizer::{optimize, result::OptimizationResult},
};

use crate::engine::batch_optimizer::{
    optimize_local_files,
    BatchOptimizationResult,
};

#[tauri::command]
pub async fn optimize_local_file(
    path: String,
    max_size_mb: Option<u64>,
) -> Result<OptimizationResult, AppError> {
    let max_size_mb = max_size_mb.unwrap_or(50);

    tauri::async_runtime::spawn_blocking(move || {
        let file = read_text_file(&path, max_size_mb)?;

        optimize(&file.content, &file.extension)
    })
    .await
    .map_err(|error| {
        AppError::new(
            "BACKGROUND_TASK_FAILED",
            format!("Optimization task failed: {error}"),
        )
    })?
}

#[tauri::command]
pub async fn optimize_local_files_command(
    paths: Vec<String>,
    output_dir: String,
    max_size_mb: Option<u64>,
) -> Result<BatchOptimizationResult, AppError> {
    let max_size_mb = max_size_mb.unwrap_or(50);

    tauri::async_runtime::spawn_blocking(move || {
        optimize_local_files(&paths, &output_dir, max_size_mb)
    })
    .await
    .map_err(|error| {
        AppError::new(
            "BACKGROUND_TASK_FAILED",
            format!("Batch optimization task failed: {error}"),
        )
    })?
}
