use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{error::AppError, validation::is_supported_extension};

pub fn scan_folder(path: &str) -> Result<Vec<String>, AppError> {
    if path.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_FOLDER_PATH",
            "Folder path cannot be empty.",
        ));
    }

    let root = Path::new(path).canonicalize().map_err(|error| {
        AppError::new(
            "FOLDER_ACCESS_FAILED",
            format!("Cannot access folder: {error}"),
        )
    })?;

    if !root.is_dir() {
        return Err(AppError::new(
            "NOT_A_DIRECTORY",
            "Selected path is not a directory.",
        ));
    }

    let mut files = Vec::new();
    scan_directory(&root, &mut files)?;

    files.sort();

    Ok(files
        .into_iter()
        .map(|file| file.to_string_lossy().into_owned())
        .collect())
}

fn scan_directory(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), AppError> {
    let entries = fs::read_dir(directory).map_err(|error| {
        AppError::new(
            "FOLDER_READ_FAILED",
            format!("Cannot read directory: {error}"),
        )
    })?;

    for entry in entries {
        let entry = entry.map_err(|error| {
            AppError::new(
                "FOLDER_ENTRY_FAILED",
                format!("Cannot read directory entry: {error}"),
            )
        })?;

        let path = entry.path();

        // Do not follow symbolic links.
        let metadata = fs::symlink_metadata(&path).map_err(|error| {
            AppError::new(
                "FILE_METADATA_FAILED",
                format!("Cannot inspect path: {error}"),
            )
        })?;

        if metadata.file_type().is_symlink() {
            continue;
        }

        if metadata.is_dir() {
            scan_directory(&path, files)?;
            continue;
        }

        if !metadata.is_file() {
            continue;
        }

        let supported = path
            .extension()
            .and_then(|extension| extension.to_str())
            .map(is_supported_extension)
            .unwrap_or(false);

        if supported {
            files.push(path);
        }
    }

    Ok(())
}
