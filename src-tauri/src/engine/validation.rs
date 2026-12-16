use std::path::{Path, PathBuf};

use crate::engine::error::AppError;

#[derive(Debug)]
pub struct ValidatedFile {
    pub path: PathBuf,
    pub file_name: String,
    pub extension: String,
    pub size: u64,
}

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "html", "htm", "css", "js", "mjs", "cjs", "json", "txt", "ts", "tsx", "jsx", "vue", "astro",
    "svelte",
];

pub fn is_supported_extension(extension: &str) -> bool {
    SUPPORTED_EXTENSIONS
        .iter()
        .any(|&supported| supported.eq_ignore_ascii_case(extension))
}

pub fn validate_file(path: &str, max_size_mb: u64) -> Result<ValidatedFile, AppError> {
    if path.trim().is_empty() {
        return Err(AppError::new("INVALID_PATH", "File path cannot be empty."));
    }

    let file_path = Path::new(path);

    let file_name = file_path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| AppError::new("INVALID_FILENAME", "Invalid file name."))?
        .to_string();

    let extension = file_path
        .extension()
        .and_then(|extension| extension.to_str())
        .ok_or_else(|| AppError::new("MISSING_EXTENSION", "File extension is missing."))?
        .to_lowercase();

    if !is_supported_extension(&extension) {
        return Err(AppError::new(
            "UNSUPPORTED_FORMAT",
            format!("Unsupported file format: .{extension}"),
        ));
    }

    let metadata = std::fs::symlink_metadata(file_path).map_err(|error| {
        AppError::new("FILE_ACCESS_FAILED", format!("Cannot access file: {error}"))
    })?;

    if metadata.file_type().is_symlink() {
        return Err(AppError::new(
            "SYMLINK_NOT_ALLOWED",
            "Symbolic links are not supported.",
        ));
    }

    if !metadata.is_file() {
        return Err(AppError::new(
            "NOT_A_FILE",
            "Selected path is not a regular file.",
        ));
    }

    let max_bytes = max_size_mb.saturating_mul(1024 * 1024);

    if metadata.len() > max_bytes {
        return Err(AppError::new(
            "FILE_TOO_LARGE",
            format!("File exceeds the maximum size of {max_size_mb} MB."),
        ));
    }

    let canonical_path = file_path.canonicalize().map_err(|error| {
        AppError::new(
            "FILE_ACCESS_FAILED",
            format!("Cannot resolve file path: {error}"),
        )
    })?;

    Ok(ValidatedFile {
        path: canonical_path,
        file_name,
        extension,
        size: metadata.len(),
    })
}
