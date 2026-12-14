use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use serde::Serialize;

use crate::engine::{
    error::AppError, file_reader::read_text_file, file_writer::write_text_file, optimizer::optimize,
};

#[derive(Debug, Clone, Serialize)]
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

fn create_unique_output_path(
    output_dir: &Path,
    file_name: &str,
    reserved: &HashSet<PathBuf>,
) -> PathBuf {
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
                Some(extension) => {
                    format!("{stem} ({counter}).{extension}")
                }
                None => {
                    format!("{stem} ({counter})")
                }
            }
        };

        let candidate = output_dir.join(candidate_name);

        if !candidate.exists() && !reserved.contains(&candidate) {
            return candidate;
        }

        counter += 1;
    }
}

fn process_file(
    source_path: &str,
    canonical_source: &Path,
    output_dir: &Path,
    max_size_mb: u64,
    reserved: &mut HashSet<PathBuf>,
    cancellation: &AtomicBool,
) -> BatchFileResult {
    let file_name = match canonical_source.file_name().and_then(|name| name.to_str()) {
        Some(name) => name,
        None => {
            return failed_result(source_path, "Invalid source file name.".to_string());
        }
    };

    let canonical_source_string = canonical_source.to_string_lossy().into_owned();

    let file = match read_text_file(&canonical_source_string, max_size_mb) {
        Ok(file) => file,
        Err(error) => {
            return failed_result(source_path, format!("{}: {}", error.code, error.message));
        }
    };

    let optimized = match optimize(&file.content, &file.extension) {
        Ok(result) => result,
        Err(error) => {
            return failed_result(source_path, format!("{}: {}", error.code, error.message));
        }
    };

    let output_path = create_unique_output_path(output_dir, file_name, reserved);

    let output_path_string = output_path.to_string_lossy().into_owned();

    if cancellation.load(Ordering::Acquire) {
        return cancelled_result(source_path);
    }

    if let Err(error) = write_text_file(&output_path_string, &optimized.output, false) {
        return failed_result(source_path, format!("{}: {}", error.code, error.message));
    }

    reserved.insert(output_path.clone());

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

pub fn optimize_local_files(
    paths: &[String],
    output_dir: &str,
    max_size_mb: u64,
) -> Result<BatchOptimizationResult, AppError> {
    let cancellation = AtomicBool::new(false);

    optimize_local_files_with_progress(paths, output_dir, max_size_mb, &cancellation, |_, _, _| {})
}

pub fn optimize_local_files_with_progress<F>(
    paths: &[String],
    output_dir: &str,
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

    if output_dir.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output directory cannot be empty.",
        ));
    }

    let canonical_output_dir = Path::new(output_dir).canonicalize().map_err(|error| {
        AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            format!("Cannot resolve output directory: {error}"),
        )
    })?;

    if !canonical_output_dir.is_dir() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output path is not a directory.",
        ));
    }

    let mut results = Vec::with_capacity(paths.len());
    let mut seen_sources = HashSet::new();
    let mut reserved_outputs = HashSet::new();

    for source_path in paths {
        let result = if cancellation.load(Ordering::Acquire) {
            cancelled_result(source_path)
        } else {
            match Path::new(source_path).canonicalize() {
                Err(error) => failed_result(source_path, format!("INVALID_SOURCE_PATH: {error}")),

                Ok(canonical_source) => {
                    if !seen_sources.insert(canonical_source.clone()) {
                        failed_result(
                            source_path,
                            "DUPLICATE_SOURCE: This file was already included in the batch."
                                .to_string(),
                        )
                    } else if canonical_source.parent() == Some(canonical_output_dir.as_path()) {
                        failed_result(
                            source_path,
                            "UNSAFE_OUTPUT_DIRECTORY: Output directory cannot be the same as the source file directory."
                                .to_string(),
                        )
                    } else {
                        process_file(
                            source_path,
                            &canonical_source,
                            &canonical_output_dir,
                            max_size_mb,
                            &mut reserved_outputs,
                            cancellation,
                        )
                    }
                }
            }
        };

        results.push(result);

        on_progress(
            results.len(),
            paths.len(),
            results.last().expect("Result was just inserted"),
        );
    }

    let succeeded = results
        .iter()
        .filter(|result| result.status == "success")
        .count();

    let failed = results
        .iter()
        .filter(|result| result.status == "failed")
        .count();

    let cancelled = results
        .iter()
        .filter(|result| result.status == "cancelled")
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

    #[test]
    fn rejects_output_directory_same_as_source_directory() {
        let temp = tempdir().unwrap();

        let source = temp.path().join("app.js");
        fs::write(&source, "const value = 1;").unwrap();

        let source_dir = temp.path().to_str().unwrap();

        let result =
            optimize_local_files(&[source.to_string_lossy().into_owned()], source_dir, 50).unwrap();

        assert_eq!(result.succeeded, 0);
        assert_eq!(result.failed, 1);
        assert!(
            result.results[0]
                .error
                .as_deref()
                .unwrap()
                .contains("UNSAFE_OUTPUT_DIRECTORY")
        );
    }

    #[test]
    fn rejects_duplicate_source_files() {
        let temp = tempdir().unwrap();

        let source = temp.path().join("app.js");
        let output = temp.path().join("optimized");

        fs::create_dir(&output).unwrap();
        fs::write(&source, "const value = 1;").unwrap();

        let source_path = source.to_string_lossy().into_owned();
        let output_path = output.to_string_lossy().into_owned();

        let result =
            optimize_local_files(&[source_path.clone(), source_path], &output_path, 50).unwrap();

        assert_eq!(result.total_files, 2);
        assert_eq!(result.succeeded, 1);
        assert_eq!(result.failed, 1);

        assert!(result.results.iter().any(|item| {
            item.error
                .as_deref()
                .unwrap_or("")
                .contains("DUPLICATE_SOURCE")
        }));
    }

    #[test]
    fn generates_unique_names_for_duplicate_file_names() {
        let temp = tempdir().unwrap();

        let source_a = temp.path().join("source-a");
        let source_b = temp.path().join("source-b");
        let output = temp.path().join("optimized");

        fs::create_dir(&source_a).unwrap();
        fs::create_dir(&source_b).unwrap();
        fs::create_dir(&output).unwrap();

        let file_a = source_a.join("app.js");
        let file_b = source_b.join("app.js");

        fs::write(&file_a, "const first = 1;").unwrap();
        fs::write(&file_b, "const second = 2;").unwrap();

        let result = optimize_local_files(
            &[
                file_a.to_string_lossy().into_owned(),
                file_b.to_string_lossy().into_owned(),
            ],
            output.to_str().unwrap(),
            50,
        )
        .unwrap();

        assert_eq!(result.total_files, 2);
        assert_eq!(result.succeeded, 2);
        assert_eq!(result.failed, 0);

        assert!(output.join("app.js").is_file());
        assert!(output.join("app (2).js").is_file());
    }
}
