
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::engine::{
    error::AppError,
    file_reader::read_text_file,
    file_writer::write_text_file,
    optimizer::optimize,
};

#[derive(Debug, Serialize)]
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

fn process_file(
    source_path: &str,
    output_dir: &Path,
    max_size_mb: u64,
) -> BatchFileResult {
    let file_name = match Path::new(source_path)
        .file_name()
        .and_then(|name| name.to_str())
    {
        Some(name) => name,
        None => {
            return failed_result(
                source_path,
                "Invalid source file name.".to_string(),
            );
        }
    };

    let file = match read_text_file(source_path, max_size_mb) {
        Ok(file) => file,
        Err(error) => {
            return failed_result(
                source_path,
                format!("{}: {}", error.code, error.message),
            );
        }
    };

    let optimized = match optimize(&file.content, &file.extension) {
        Ok(result) => result,
        Err(error) => {
            return failed_result(
                source_path,
                format!("{}: {}", error.code, error.message),
            );
        }
    };

    let output_path: PathBuf = output_dir.join(file_name);
    let output_path_string = output_path.to_string_lossy().into_owned();

    if let Err(error) = write_text_file(
        &output_path_string,
        &optimized.output,
        false,
    ) {
        return failed_result(
            source_path,
            format!("{}: {}", error.code, error.message),
        );
    }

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
    if output_dir.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output directory cannot be empty.",
        ));
    }

    let output_path = Path::new(output_dir);

    if !output_path.is_dir() {
        return Err(AppError::new(
            "INVALID_OUTPUT_DIRECTORY",
            "Output directory does not exist or is not a directory.",
        ));
    }

    let results: Vec<BatchFileResult> = paths
        .iter()
        .map(|path| process_file(path, output_path, max_size_mb))
        .collect();

    let succeeded = results
        .iter()
        .filter(|result| result.status == "success")
        .count();

    let failed = results.len() - succeeded;

    Ok(BatchOptimizationResult {
        total_files: results.len(),
        succeeded,
        failed,
        results,
    })
}
