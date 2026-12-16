use serde::Serialize;
use std::{fs::File, io::Read};

use crate::engine::{error::AppError, validation::validate_file};

#[derive(Serialize)]
pub struct FileReadResult {
    pub file_name: String,
    pub extension: String,
    pub size: u64,
    pub content: String,
}

pub fn read_text_file(path: &str, max_size_mb: u64) -> Result<FileReadResult, AppError> {
    let validated = validate_file(path, max_size_mb)?;

    let file = File::open(&validated.path).map_err(|error| {
        AppError::new("FILE_OPEN_FAILED", format!("Failed to open file: {error}"))
    })?;

    let metadata = file.metadata().map_err(|error| {
        AppError::new(
            "FILE_METADATA_FAILED",
            format!("Failed to read file metadata: {error}"),
        )
    })?;

    if !metadata.is_file() {
        return Err(AppError::new(
            "NOT_A_FILE",
            "Selected path is not a regular file.",
        ));
    }

    let max_bytes = max_size_mb.saturating_mul(1024 * 1024);

    if validated.size > max_bytes || metadata.len() > max_bytes {
        return Err(AppError::new(
            "FILE_TOO_LARGE",
            format!("File exceeds the maximum size of {max_size_mb} MB."),
        ));
    }

    let capacity = usize::try_from(metadata.len()).unwrap_or(0);
    let mut bytes = Vec::with_capacity(capacity);

    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| {
            AppError::new("FILE_READ_FAILED", format!("Failed to read file: {error}"))
        })?;

    if bytes.len() as u64 > max_bytes {
        return Err(AppError::new(
            "FILE_TOO_LARGE",
            format!("File exceeds the maximum size of {max_size_mb} MB."),
        ));
    }

    let size = bytes.len() as u64;

    let content = String::from_utf8(bytes)
        .map_err(|_| AppError::new("INVALID_ENCODING", "File is not valid UTF-8 text."))?;

    Ok(FileReadResult {
        file_name: validated.file_name,
        extension: validated.extension,
        size,
        content,
    })
}
