use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{error::AppError, file_reader::read_text_file};

pub const COMPONENT_SCAN_EXTENSIONS: &[&str] =
    &["html", "htm", "css", "js", "mjs", "cjs", "ts"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentFileReport {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub line_count: usize,
    pub size: u64,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentScanSummary {
    pub target: String,
    pub threshold: usize,
    pub total_files: usize,
    pub safe: usize,
    pub warnings: usize,
    pub failed: usize,
    pub total_lines: usize,
    pub files: Vec<ComponentFileReport>,
}

pub fn is_component_scan_extension(ext: &str) -> bool {
    let lower = ext.to_ascii_lowercase();
    COMPONENT_SCAN_EXTENSIONS.contains(&lower.as_str())
}

fn count_lines(content: &str) -> usize {
    if content.is_empty() {
        return 0;
    }

    content.lines().count()
        + usize::from(content.ends_with('\n') || content.ends_with('\r'))
}

fn collect_component_files(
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

        let path = entry.path();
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
            if !recursive {
                continue;
            }
            let folder_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(folder_name, "node_modules" | ".git" | "target" | "dist") {
                continue;
            }
            collect_component_files(&path, true, files)?;
            continue;
        }

        if !metadata.is_file() {
            continue;
        }

        let supported = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(is_component_scan_extension)
            .unwrap_or(false);

        if supported {
            files.push(path);
        }
    }

    Ok(())
}

pub fn scan_component_lines(
    target: &str,
    threshold: usize,
    max_size_mb: u64,
) -> Result<ComponentScanSummary, AppError> {
    scan_component_lines_with_scope(target, threshold, max_size_mb, true)
}

pub fn scan_component_lines_with_scope(
    target: &str,
    threshold: usize,
    max_size_mb: u64,
    recursive: bool,
) -> Result<ComponentScanSummary, AppError> {
    if target.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_TARGET_PATH",
            "Target path cannot be empty.",
        ));
    }

    let root = Path::new(target).canonicalize().map_err(|error| {
        AppError::new(
            "TARGET_ACCESS_FAILED",
            format!("Cannot access target path: {error}"),
        )
    })?;

    let mut candidate_paths = Vec::new();
    if root.is_dir() {
        collect_component_files(&root, recursive, &mut candidate_paths)?;
        candidate_paths.sort();
    } else if root.is_file() {
        candidate_paths.push(root.clone());
    } else {
        return Err(AppError::new(
            "INVALID_TARGET_PATH",
            "Target path must be a regular file or directory.",
        ));
    }

    let mut files = Vec::with_capacity(candidate_paths.len());
    let mut safe = 0usize;
    let mut warnings = 0usize;
    let mut failed = 0usize;
    let mut total_lines = 0usize;

    for path in candidate_paths {
        let path_str = path.to_string_lossy().into_owned();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();

        match read_text_file(&path_str, max_size_mb) {
            Ok(file) => {
                let line_count = count_lines(&file.content);
                let is_warning = line_count > threshold;
                let status = if is_warning {
                    warnings += 1;
                    "warning"
                } else {
                    safe += 1;
                    "safe"
                };

                total_lines += line_count;
                files.push(ComponentFileReport {
                    path: path_str,
                    name,
                    extension,
                    line_count,
                    size: file.size,
                    status: status.to_string(),
                    error: None,
                });
            }
            Err(error) => {
                failed += 1;
                files.push(ComponentFileReport {
                    path: path_str,
                    name,
                    extension,
                    line_count: 0,
                    size: 0,
                    status: "failed".to_string(),
                    error: Some(format!("{}: {}", error.code, error.message)),
                });
            }
        }
    }

    Ok(ComponentScanSummary {
        target: root.to_string_lossy().into_owned(),
        threshold,
        total_files: files.len(),
        safe,
        warnings,
        failed,
        total_lines,
        files,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn scans_only_top_level_components_when_non_recursive() {
        let temp = tempdir().unwrap();
        let nested = temp.path().join("nested");
        fs::create_dir_all(&nested).unwrap();

        fs::write(temp.path().join("top.js"), "const a = 1;\n").unwrap();
        fs::write(nested.join("deep.js"), "const b = 2;\n").unwrap();

        let summary =
            scan_component_lines_with_scope(temp.path().to_str().unwrap(), 500, 50, false)
                .unwrap();

        assert_eq!(summary.total_files, 1);
        assert_eq!(summary.files[0].name, "top.js");
    }
}
