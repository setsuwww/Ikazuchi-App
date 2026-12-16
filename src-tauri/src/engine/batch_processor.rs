use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

use serde::Serialize;

use crate::engine::{error::AppError, file_reader::read_text_file, file_writer::write_text_file};

// Shared output modes for batch operations.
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

// Shared result for an individual batch file.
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

// Shared batch summary.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOptimizationResult {
    pub total_files: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub cancelled: usize,
    pub results: Vec<BatchFileResult>,
}

// Output returned by an operation-specific processor.
pub(super) struct BatchProcessOutput {
    pub format: String,
    pub output: String,
    pub original_size: u64,
    pub optimized_size: u64,
    pub saved_bytes: u64,
    pub saved_percentage: f64,
}

// Create a failed result without stopping the batch.
pub(super) fn failed_result(source_path: &str, error: String) -> BatchFileResult {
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

// Create a cancelled result.
pub(super) fn cancelled_result(source_path: &str) -> BatchFileResult {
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

// Convert application errors into readable messages.
pub(super) fn error_message(error: AppError) -> String {
    format!("{}: {}", error.code, error.message)
}

// Validate and canonicalize a source file.
pub(super) fn canonicalize_source(path: &str) -> Result<PathBuf, AppError> {
    let source = Path::new(path);

    let metadata = fs::symlink_metadata(source).map_err(|error| {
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

// Generate a unique output filename.
pub(super) fn unique_output_path(
    directory: &Path,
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

// Resolve the output path according to the selected mode.
pub(super) fn prepare_output_path(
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

// Validate and create the output directory.
pub(super) fn validate_output_directory(path: &str) -> Result<PathBuf, AppError> {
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

pub struct ProcessContext<'a> {
    pub source_path: &'a str,
    pub canonical_source: &'a Path,
    pub output_dir: Option<&'a Path>,
    pub source_root: Option<&'a Path>,
    pub mode: OutputMode,
    pub max_size_mb: u64,
}

fn process_file<F>(
    ctx: &ProcessContext<'_>,
    reserved: &mut HashSet<PathBuf>,
    cancellation: &AtomicBool,
    processor: &mut F,
) -> BatchFileResult
where
    F: FnMut(&str, &str) -> Result<BatchProcessOutput, AppError>,
{
    if cancellation.load(Ordering::Acquire) {
        return cancelled_result(ctx.source_path);
    }

    let canonical_source_string = ctx.canonical_source.to_string_lossy().into_owned();

    let file = match read_text_file(&canonical_source_string, ctx.max_size_mb) {
        Ok(file) => file,
        Err(error) => return failed_result(ctx.source_path, error_message(error)),
    };

    let processed = match processor(&file.content, &file.extension) {
        Ok(result) => result,
        Err(error) => return failed_result(ctx.source_path, error_message(error)),
    };

    if cancellation.load(Ordering::Acquire) {
        return cancelled_result(ctx.source_path);
    }

    let output_path = match prepare_output_path(
        ctx.canonical_source,
        ctx.output_dir,
        ctx.source_root,
        ctx.mode,
        reserved,
    ) {
        Ok(path) => path,
        Err(error) => return failed_result(ctx.source_path, error_message(error)),
    };

    let output_path_string = output_path.to_string_lossy().into_owned();
    let overwrite = ctx.mode == OutputMode::OverwriteSource;

    if let Err(error) = write_text_file(&output_path_string, &processed.output, overwrite) {
        return failed_result(ctx.source_path, error_message(error));
    }

    reserved.insert(output_path);

    BatchFileResult {
        source_path: ctx.source_path.to_string(),
        output_path: Some(output_path_string),
        status: "success".to_string(),
        format: Some(processed.format),
        original_size: Some(processed.original_size),
        optimized_size: Some(processed.optimized_size),
        saved_bytes: Some(processed.saved_bytes),
        saved_percentage: Some(processed.saved_percentage),
        error: None,
    }
}

pub struct BatchConfig<'a> {
    pub paths: &'a [String],
    pub output_dir: Option<&'a str>,
    pub source_root: Option<&'a str>,
    pub output_mode: &'a str,
    pub max_size_mb: u64,
}

pub struct BatchConfigOwned {
    pub paths: Vec<String>,
    pub output_dir: Option<String>,
    pub source_root: Option<String>,
    pub output_mode: String,
    pub max_size_mb: u64,
}

impl BatchConfigOwned {
    pub fn to_config(&self) -> BatchConfig<'_> {
        BatchConfig {
            paths: &self.paths,
            output_dir: self.output_dir.as_deref(),
            source_root: self.source_root.as_deref(),
            output_mode: &self.output_mode,
            max_size_mb: self.max_size_mb,
        }
    }
}

impl<'a> From<&BatchConfig<'a>> for BatchConfigOwned {
    fn from(config: &BatchConfig<'a>) -> Self {
        Self {
            paths: config.paths.to_vec(),
            output_dir: config.output_dir.map(String::from),
            source_root: config.source_root.map(String::from),
            output_mode: config.output_mode.to_string(),
            max_size_mb: config.max_size_mb,
        }
    }
}

pub(super) fn process_files_with_progress<F, P>(
    config: &BatchConfig<'_>,
    cancellation: &AtomicBool,
    mut processor: F,
    mut on_progress: P,
) -> Result<BatchOptimizationResult, AppError>
where
    F: FnMut(&str, &str) -> Result<BatchProcessOutput, AppError>,
    P: FnMut(usize, usize, &BatchFileResult),
{
    if config.paths.is_empty() {
        return Err(AppError::new(
            "EMPTY_BATCH",
            "At least one source file must be selected.",
        ));
    }

    let mode = OutputMode::parse(config.output_mode)?;

    let canonical_output_dir = if mode == OutputMode::OverwriteSource {
        None
    } else {
        Some(validate_output_directory(
            config.output_dir.unwrap_or_default(),
        )?)
    };

    let canonical_source_root = if mode == OutputMode::PreserveStructure {
        let root = config.source_root.ok_or_else(|| {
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

    if let Some(root) = &canonical_source_root
        && !root.is_dir()
    {
        return Err(AppError::new(
            "INVALID_SOURCE_ROOT",
            "Source root is not a directory.",
        ));
    }

    let mut results = Vec::with_capacity(config.paths.len());
    let mut seen_sources = HashSet::with_capacity(config.paths.len());
    let mut reserved_outputs = HashSet::with_capacity(config.paths.len());

    for source_path in config.paths {
        let result = if cancellation.load(Ordering::Acquire) {
            cancelled_result(source_path)
        } else {
            match canonicalize_source(source_path) {
                Err(error) => failed_result(source_path, format!("INVALID_SOURCE_PATH: {error}")),

                Ok(canonical_source) => {
                    if seen_sources.contains(&canonical_source) {
                        failed_result(
                            source_path,
                            "DUPLICATE_SOURCE: This file was already included in the batch."
                                .to_string(),
                        )
                    } else {
                        let ctx = ProcessContext {
                            source_path,
                            canonical_source: &canonical_source,
                            output_dir: canonical_output_dir.as_deref(),
                            source_root: canonical_source_root.as_deref(),
                            mode,
                            max_size_mb: config.max_size_mb,
                        };

                        let file_result =
                            process_file(&ctx, &mut reserved_outputs, cancellation, &mut processor);
                        seen_sources.insert(canonical_source);
                        file_result
                    }
                }
            }
        };

        on_progress(results.len() + 1, config.paths.len(), &result);
        results.push(result);
    }

    let (succeeded, failed, cancelled) =
        results.iter().fold((0, 0, 0), |(ok, err, cancel), item| {
            match item.status.as_str() {
                "success" => (ok + 1, err, cancel),
                "failed" => (ok, err + 1, cancel),
                "cancelled" => (ok, err, cancel + 1),
                _ => (ok, err, cancel),
            }
        });

    Ok(BatchOptimizationResult {
        total_files: results.len(),
        succeeded,
        failed,
        cancelled,
        results,
    })
}
