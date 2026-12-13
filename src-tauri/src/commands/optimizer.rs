use crate::engine::{
    error::AppError,
    file_reader::read_text_file,
    optimizer::{optimize, result::OptimizationResult},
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
