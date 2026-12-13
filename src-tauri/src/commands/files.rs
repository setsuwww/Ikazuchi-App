use crate::engine::{
    error::AppError,
    file_reader::{FileReadResult, read_text_file},
};

use crate::engine::file_writer::{FileWriteResult, write_text_file};

#[tauri::command]
pub async fn read_local_text_file(
    path: String,
    max_size_mb: Option<u64>,
) -> Result<FileReadResult, AppError> {
    let max_size_mb = max_size_mb.unwrap_or(50);

    tauri::async_runtime::spawn_blocking(move || read_text_file(&path, max_size_mb))
        .await
        .map_err(|error| {
            AppError::new(
                "BACKGROUND_TASK_FAILED",
                format!("Background task failed: {error}"),
            )
        })?
}

#[tauri::command]
pub async fn write_local_text_file(
    path: String,
    content: String,
    overwrite: Option<bool>,
) -> Result<FileWriteResult, AppError> {
    let overwrite = overwrite.unwrap_or(false);

    tauri::async_runtime::spawn_blocking(move || write_text_file(&path, &content, overwrite))
        .await
        .map_err(|error| {
            AppError::new(
                "BACKGROUND_TASK_FAILED",
                format!("File writing task failed: {error}"),
            )
        })?
}
