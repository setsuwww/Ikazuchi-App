use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use serde::Serialize;

use crate::engine::{
    error::AppError, file_reader::read_text_file, file_writer::write_text_file, optimizer::optimize,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputMode {
    Directory,
    PreserveStructure,
    OverwriteSource,
}

impl OutputMode {
    pub fn parse(value: &str) -> Result<Self, AppError> {
        match value {
            "directory" => Ok(Self::Directory),
            "preserve_structure" => Ok(Self::PreserveStructure),
            "overwrite_source" => Ok(Self::OverwriteSource),
            _ => Err(AppError::new(
                "INVALID_OUTPUT_MODE",
                format!("Unsupported output mode: {value}"),
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchFileResult {
    pub source_path: String,
    pub output_path: Option<String>,
    pub status: String,
    pub format: Option<String>,
    pub original_size: Option<u64>,
    pub optimized_size: Option<u64>,
    pub saved_bytes: Option<u64>,
    pub saved_percentage: Option<f64>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOptimizationResult {
    pub total_files: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub results: Vec<BatchFileResult>,
}

fn failed_result(source_path: &str, error: String) -> BatchFileResult {
    BatchFileResult {
        source_path: source_path.to_string(),
        output_path: None,
        status: "failed".to_string(),
        format: None,
        original_size: None,
        optimized_size: None,
        saved_bytes: None,
        saved_percentage: None,
        error: Some(error),
    }
}

fn cancelled_result(source_path: &str) -> BatchFileResult {
    BatchFileResult {
        source_path: source_path.to_string(),
        output_path: None,
        status: "cancelled".to_string(),
        format: None,
        original_size: None,
        optimized_size: None,
        saved_bytes: None,
        saved_percentage: None,
        error: None,
    }
}

fn error_message(error: AppError) -> String {
    format!("{}: {}", error.code, error.message)
}

fn canonicalize_source(path: &str) -> Result<PathBuf, AppError> {
    let source = Path::new(path);

    let metadata = std::fs::symlink_metadata(source).map_err(|error| {
        AppError::new(
            "INVALID_SOURCE_PATH",
            format!("Cannot inspect source file: {error}"),
        )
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

    source.canonicalize().map_err(|error| {
        AppError::new(
            "INVALID_SOURCE_PATH",
            format!("Cannot resolve source file: {error}"),
        )
    })
}

fn unique_output_path(directory: &Path, file_name: &str, reserved: &HashSet<PathBuf>) -> PathBuf {
    let source_name = Path::new(file_name);

    let stem = source_name
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("optimized");

    let extension = source_name.extension().and_then(|ext| ext.to_str());

    let mut counter = 1;

    loop {
        let candidate_name = if counter == 1 {
            file_name.to_string()
        } else {
            match extension {
                Some(extension) => format!("{stem} ({counter}).{extension}"),
                None => format!("{stem} ({counter})"),
            }
        };

        let candidate = directory.join(candidate_name);

        if !candidate.exists() && !reserved.contains(&candidate) {
            return candidate;
        }

        counter += 1;
    }
}

fn prepare_output_path(
    source: &Path,
    output_dir: Option<&Path>,
    source_root: Option<&Path>,
    mode: OutputMode,
    reserved: &HashSet<PathBuf>,
) -> Result<PathBuf, AppError> {
    match mode {
        OutputMode::OverwriteSource => Ok(source.to_path_buf()),

        OutputMode::Directory => {
            let output_dir = output_dir.ok_or_else(|| {
                AppError::new("MISSING_OUTPUT_DIRECTORY", "Output directory is required.")
            })?;

            let file_name = source
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| AppError::new("INVALID_FILENAME", "Invalid source file name."))?;

            Ok(unique_output_path(output_dir, file_name, reserved))
        }

        OutputMode::PreserveStructure => {
            let output_dir = output_dir.ok_or_else(|| {
                AppError::new("MISSING_OUTPUT_DIRECTORY", "Output directory is required.")
            })?;

            let source_root = source_root.ok_or_else(|| {
                AppError::new(
                    "MISSING_SOURCE_ROOT",
                    "Source folder is required to preserve directory structure.",
                )
            })?;

            let relative_path = source.strip_prefix(source_root).map_err(|_| {
                AppError::new(
                    "INVALID_SOURCE_ROOT",
                    "Source file is outside the selected source folder.",
                )
            })?;

            let parent = relative_path.parent().unwrap_or_else(|| Path::new(""));
            let output_parent = output_dir.join(parent);

            fs::create_dir_all(&output_parent).map_err(|error| {
                AppError::new(
                    "OUTPUT_DIRECTORY_CREATE_FAILED",
                    format!("Cannot create output directory: {error}"),
                )
            })?;

            let file_name = relative_path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| AppError::new("INVALID_FILENAME", "Invalid source file name."))?;

            Ok(unique_output_path(&output_parent, file_name, reserved))
        }
    }
}

fn process_file(
    source_path: &str,
    output_dir: Option<&Path>,
    source_root: Option<&Path>,
    mode: OutputMode,
    max_size_mb: u64,
    reserved: &mut HashSet<PathBuf>,
    cancellation: &AtomicBool,
) -> BatchFileResult {
    if cancellation.load(Ordering::Acquire) {
        return cancelled_result(source_path);
    }

    let canonical_source = match canonicalize_source(source_path) {
        Ok(path) => path,
        Err(error) => {
            return failed_result(source_path, format!("INVALID_SOURCE_PATH: {error}"));
        }
    };

    let canonical_source_string = canonical_source.to_string_lossy().into_owned();

    let file = match read_text_file(&canonical_source_string, max_size_mb) {
        Ok(file) => file,
        Err(error) => return failed_result(source_path, error_message(error)),
    };

    let optimized = match optimize(&file.content, &file.extension) {
        Ok(result) => result,
        Err(error) => return failed_result(source_path, error_message(error)),
    };

    if cancellation.load(Ordering::Acquire) {
        return cancelled_result(source_path);
    }

    let output_path =
        match prepare_output_path(&canonical_source, output_dir, source_root, mode, reserved) {
            Ok(path) => path,
            Err(error) => return failed_result(source_path, error_message(error)),
        };

    let output_path_string = output_path.to_string_lossy().into_owned();

    let overwrite = mode == OutputMode::OverwriteSource;

    if let Err(error) = write_text_file(&output_path_string, &optimized.output, overwrite) {
        return failed_result(source_path, error_message(error));
    }

    reserved.insert(output_path);

    BatchFileResult {
        source_path: source_path.to_string(),
        output_path: Some(output_path_string),
        status: "success".to_string(),
        format: Some(optimized.format),
        original_size: Some(optimized.original_size),
        optimized_size: Some(optimized.optimized_size),
        saved_bytes: Some(optimized.saved_bytes),
        saved_percentage: Some(optimized.saved_percentage),
        error: None,
    }
}

fn validate_output_directory(path: &str) -> Result<PathBuf, AppError> {
    if path.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output directory cannot be empty.",
        ));
    }

    let output_path = Path::new(path);

    fs::create_dir_all(output_path).map_err(|error| {
        AppError::new(
            "OUTPUT_DIRECTORY_CREATE_FAILED",
            format!("Cannot create output directory: {error}"),
        )
    })?;

    let canonical = output_path.canonicalize().map_err(|error| {
        AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            format!("Cannot resolve output directory: {error}"),
        )
    })?;

    if !canonical.is_dir() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output path is not a directory.",
        ));
    }

    Ok(canonical)
}

pub fn optimize_files_with_progress<F>(
    paths: &[String],
    output_dir: Option<&str>,
    source_root: Option<&str>,
    output_mode: &str,
    max_size_mb: u64,
    cancellation: &AtomicBool,
    mut on_progress: F,
) -> Result<BatchOptimizationResult, AppError>
where
    F: FnMut(usize, usize, &BatchFileResult),
{
    if paths.is_empty() {
        return Err(AppError::new(
            "EMPTY_BATCH",
            "At least one source file must be selected.",
        ));
    }

    let mode = OutputMode::parse(output_mode)?;

    let canonical_output_dir = if mode == OutputMode::OverwriteSource {
        None
    } else {
        Some(validate_output_directory(output_dir.unwrap_or_default())?)
    };

    let canonical_source_root = if mode == OutputMode::PreserveStructure {
        let root = source_root.ok_or_else(|| {
            AppError::new(
                "MISSING_SOURCE_ROOT",
                "Source folder is required to preserve directory structure.",
            )
        })?;

        Some(Path::new(root).canonicalize().map_err(|error| {
            AppError::new(
                "INVALID_SOURCE_ROOT",
                format!("Cannot resolve source folder: {error}"),
            )
        })?)
    } else {
        None
    };

    if let Some(root) = &canonical_source_root {
        if !root.is_dir() {
            return Err(AppError::new(
                "INVALID_SOURCE_ROOT",
                "Source root is not a directory.",
            ));
        }
    }

    let mut results = Vec::with_capacity(paths.len());
    let mut seen_sources = HashSet::new();
    let mut reserved_outputs = HashSet::new();

    for source_path in paths {
        let result = if cancellation.load(Ordering::Acquire) {
            cancelled_result(source_path)
        } else {
            match canonicalize_source(source_path) {
                Err(error) => failed_result(source_path, format!("INVALID_SOURCE_PATH: {error}")),

                Ok(canonical_source) => {
                    if !seen_sources.insert(canonical_source.clone()) {
                        failed_result(
                            source_path,
                            "DUPLICATE_SOURCE: This file was already included in the batch."
                                .to_string(),
                        )
                    } else {
                        process_file(
                            source_path,
                            canonical_output_dir.as_deref(),
                            canonical_source_root.as_deref(),
                            mode,
                            max_size_mb,
                            &mut reserved_outputs,
                            cancellation,
                        )
                    }
                }
            }
        };

        results.push(result);

        if let Some(item) = results.last() {
            on_progress(results.len(), paths.len(), item);
        }
    }

    let succeeded = results
        .iter()
        .filter(|item| item.status == "success")
        .count();

    let failed = results
        .iter()
        .filter(|item| item.status == "failed")
        .count();

    let cancelled = results
        .iter()
        .filter(|item| item.status == "cancelled")
        .count();

    Ok(BatchOptimizationResult {
        total_files: results.len(),
        succeeded,
        failed,
        cancelled,
        results,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    fn run_batch(
        paths: &[String],
        output_dir: Option<&str>,
        source_root: Option<&str>,
        mode: &str,
    ) -> BatchOptimizationResult {
        optimize_files_with_progress(
            paths,
            output_dir,
            source_root,
            mode,
            50,
            &AtomicBool::new(false),
            |_, _, _| {},
        )
        .unwrap()
    }

    #[test]
    fn writes_optimized_file_to_output_directory() {
        let temp = tempdir().unwrap();

        let source_dir = temp.path().join("source");
        let output_dir = temp.path().join("output");

        fs::create_dir(&source_dir).unwrap();
        fs::create_dir(&output_dir).unwrap();

        let source = source_dir.join("app.js");
        fs::write(&source, "const value = 1;").unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            Some(output_dir.to_str().unwrap()),
            None,
            "directory",
        );

        assert_eq!(result.succeeded, 1);
        assert!(output_dir.join("app.js").is_file());
        assert_eq!(fs::read_to_string(&source).unwrap(), "const value = 1;");
    }

    #[test]
    fn preserves_nested_folder_structure() {
        let temp = tempdir().unwrap();

        let source_dir = temp.path().join("source");
        let output_dir = temp.path().join("output");
        let nested = source_dir.join("components");

        fs::create_dir_all(&nested).unwrap();
        fs::create_dir(&output_dir).unwrap();

        let source = nested.join("Button.vue");
        fs::write(&source, "<template>\n  <button>Hello</button>\n</template>").unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            Some(output_dir.to_str().unwrap()),
            Some(source_dir.to_str().unwrap()),
            "preserve_structure",
        );

        assert_eq!(result.succeeded, 1);
        assert!(output_dir.join("components/Button.vue").is_file());
    }

    #[test]
    fn overwrites_source_only_in_explicit_mode() {
        let temp = tempdir().unwrap();

        let source = temp.path().join("app.js");
        fs::write(&source, "const value = 1;").unwrap();

        let original = fs::read_to_string(&source).unwrap();

        let result = run_batch(
            &[source.to_string_lossy().into_owned()],
            None,
            None,
            "overwrite_source",
        );

        assert_eq!(result.succeeded, 1);

        let expected_path = source.canonicalize().unwrap();

        assert_eq!(
            result.results[0].output_path.as_deref(),
            Some(expected_path.to_str().unwrap())
        );

        let optimized = fs::read_to_string(&source).unwrap();
        assert_ne!(optimized, original);
    }

    #[test]
    fn rejects_unknown_output_mode() {
        let result = OutputMode::parse("unknown");

        assert!(result.is_err());
    }
}
