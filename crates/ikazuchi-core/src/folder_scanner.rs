use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{error::AppError, validation::is_supported_extension};

pub fn scan_folder(path: &str) -> Result<Vec<String>, AppError> {
    scan_folder_with_scope(path, true)
}

pub fn scan_folder_with_scope(path: &str, recursive: bool) -> Result<Vec<String>, AppError> {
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
    scan_directory(&root, recursive, &mut files)?;

    files.sort();

    Ok(files
        .into_iter()
        .map(|file| file.to_string_lossy().into_owned())
        .collect())
}

fn scan_directory(
    directory: &Path,
    recursive: bool,
    files: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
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

        // Use directory entry metadata directly to avoid extra lstat syscalls per file.
        // Do not follow symbolic links.
        let file_type = entry.file_type().map_err(|error| {
            AppError::new(
                "FILE_METADATA_FAILED",
                format!("Cannot inspect path: {error}"),
            )
        })?;

        if file_type.is_symlink() {
            continue;
        }

        let path = entry.path();

        if file_type.is_dir() {
            if recursive {
                scan_directory(&path, true, files)?;
            }
            continue;
        }

        if !file_type.is_file() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_supported_files_recursively() {
        let temp = tempdir().unwrap();

        let nested = temp.path().join("src/components");
        fs::create_dir_all(&nested).unwrap();

        fs::write(temp.path().join("index.html"), "<h1>Hello</h1>").unwrap();
        fs::write(nested.join("Button.vue"), "<template></template>").unwrap();
        fs::write(temp.path().join("notes.md"), "# Notes").unwrap();

        let result = scan_folder(temp.path().to_str().unwrap()).unwrap();

        assert_eq!(result.len(), 2);
        assert!(result.iter().any(|path| path.ends_with("index.html")));
        assert!(result.iter().any(|path| path.ends_with("Button.vue")));
    }

    #[test]
    fn scans_only_top_level_files_when_non_recursive() {
        let temp = tempdir().unwrap();

        let nested = temp.path().join("src/components");
        fs::create_dir_all(&nested).unwrap();

        fs::write(temp.path().join("index.html"), "<h1>Hello</h1>").unwrap();
        fs::write(nested.join("Button.vue"), "<template></template>").unwrap();

        let result = scan_folder_with_scope(temp.path().to_str().unwrap(), false).unwrap();

        assert_eq!(result.len(), 1);
        assert!(result.iter().any(|path| path.ends_with("index.html")));
        assert!(!result.iter().any(|path| path.ends_with("Button.vue")));
    }

    #[test]
    fn rejects_non_directory_paths() {
        let temp = tempdir().unwrap();
        let file = temp.path().join("app.js");

        fs::write(&file, "const app = true;").unwrap();

        let result = scan_folder(file.to_str().unwrap());

        assert!(result.is_err());
    }
}
