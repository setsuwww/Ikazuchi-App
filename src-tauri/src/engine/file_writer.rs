use std::{fs, io::Write, path::Path};

use serde::Serialize;
use tempfile::NamedTempFile;

use crate::engine::error::AppError;

#[derive(Debug, Serialize)]
pub struct FileWriteResult {
    pub path: String,
    pub size: u64,
}

pub fn write_text_file(
    path: &str,
    content: &str,
    overwrite: bool,
) -> Result<FileWriteResult, AppError> {
    if path.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_PATH",
            "Output file path cannot be empty.",
        ));
    }

    let target = Path::new(path);

    if target.file_name().is_none() {
        return Err(AppError::new(
            "INVALID_FILENAME",
            "Output file name is invalid.",
        ));
    }

    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    if !parent.is_dir() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output directory does not exist or is not a directory.",
        ));
    }

    match fs::symlink_metadata(target) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() {
                return Err(AppError::new(
                    "SYMLINK_NOT_ALLOWED",
                    "Writing directly to a symbolic link is not allowed.",
                ));
            }

            if !metadata.is_file() {
                return Err(AppError::new(
                    "NOT_A_FILE",
                    "Output path is not a regular file.",
                ));
            }

            if !overwrite {
                return Err(AppError::new(
                    "FILE_ALREADY_EXISTS",
                    "Output file already exists. Explicit overwrite permission is required.",
                ));
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(AppError::new(
                "OUTPUT_ACCESS_FAILED",
                format!("Cannot inspect output path: {error}"),
            ));
        }
    }

    let mut temporary = NamedTempFile::new_in(parent).map_err(|error| {
        AppError::new(
            "TEMP_FILE_CREATE_FAILED",
            format!("Failed to create temporary file: {error}"),
        )
    })?;

    temporary.write_all(content.as_bytes()).map_err(|error| {
        AppError::new(
            "FILE_WRITE_FAILED",
            format!("Failed to write temporary file: {error}"),
        )
    })?;

    temporary.flush().map_err(|error| {
        AppError::new(
            "FILE_FLUSH_FAILED",
            format!("Failed to flush temporary file: {error}"),
        )
    })?;

    temporary.as_file().sync_all().map_err(|error| {
        AppError::new(
            "FILE_SYNC_FAILED",
            format!("Failed to synchronize temporary file: {error}"),
        )
    })?;

    let persist_result = if overwrite {
        temporary.persist(target)
    } else {
        temporary.persist_noclobber(target)
    };

    persist_result.map_err(|error| {
        AppError::new(
            "ATOMIC_REPLACE_FAILED",
            format!("Failed to commit output file: {}", error.error),
        )
    })?;

    // Best-effort directory synchronization on Unix.
    // The file has already been committed if this step fails.
    #[cfg(unix)]
    {
        if let Ok(directory) = fs::File::open(parent) {
            let _ = directory.sync_all();
        }
    }

    Ok(FileWriteResult {
        path: target.to_string_lossy().into_owned(),
        size: content.len() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn writes_new_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("output.js");

        let result =
            write_text_file(path.to_str().unwrap(), "console.log('hello');", false).unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "console.log('hello');");
        assert_eq!(result.size, 21);
    }

    #[test]
    fn rejects_existing_file_without_overwrite() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("output.js");

        fs::write(&path, "original").unwrap();

        let result = write_text_file(path.to_str().unwrap(), "replacement", false);

        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "original");
    }

    #[test]
    fn atomically_replaces_existing_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("output.js");

        fs::write(&path, "original").unwrap();

        write_text_file(path.to_str().unwrap(), "optimized", true).unwrap();

        assert_eq!(fs::read_to_string(&path).unwrap(), "optimized");
    }

    #[test]
    fn rejects_missing_output_directory() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing/output.js");

        let result = write_text_file(path.to_str().unwrap(), "content", false);

        assert!(result.is_err());
    }
}
