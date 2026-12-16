use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};

use crate::engine::{
    batch_optimizer::{BatchFileResult, BatchOptimizationResult, optimize_files_with_progress},
    batch_simplifier::simplify_files_with_progress,
    error::AppError,
    file_reader::read_text_file,
    folder_scanner::scan_folder,
<<<<<<< HEAD
    history::record_batch_from_paths, // <-- TAMBAHKAN INI
=======
    history::record_batch_from_paths,
>>>>>>> origin/feat/rust-backend
    optimizer::{optimize, result::OptimizationResult},
};

#[derive(Default)]
pub struct BatchTaskState {
    active: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl BatchTaskState {
    fn register(&self, batch_id: &str) -> Result<Arc<AtomicBool>, AppError> {
        let mut active = self
            .active
            .lock()
            .map_err(|_| AppError::new("BATCH_STATE_FAILED", "Cannot access batch task state."))?;

        if active.contains_key(batch_id) {
            return Err(AppError::new(
                "BATCH_ALREADY_RUNNING",
                "A batch with this ID is already running.",
            ));
        }

        let cancellation = Arc::new(AtomicBool::new(false));
        active.insert(batch_id.to_string(), Arc::clone(&cancellation));
        Ok(cancellation)
    }

    fn remove(&self, batch_id: &str) {
        if let Ok(mut active) = self.active.lock() {
            active.remove(batch_id);
        }
    }

    fn cancel(&self, batch_id: &str) -> Result<(), AppError> {
        let active = self
            .active
            .lock()
            .map_err(|_| AppError::new("BATCH_STATE_FAILED", "Cannot access batch task state."))?;

        let cancellation = active.get(batch_id).ok_or_else(|| {
            AppError::new(
                "BATCH_NOT_FOUND",
                "The requested batch is no longer running.",
            )
        })?;

        cancellation.store(true, Ordering::Release);
        Ok(())
    }
}

#[derive(Clone, Copy)]
enum BatchKind {
    Optimize,
    Simplify,
}

impl BatchKind {
    const fn progress_event(self) -> &'static str {
        match self {
            Self::Optimize => "batch-optimization-progress",
            Self::Simplify => "batch-simplification-progress",
        }
    }

    const fn history_operation(self) -> &'static str {
        match self {
            Self::Optimize => "optimize",
            Self::Simplify => "simplify",
        }
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
struct BatchProgressEvent<'a> {
    batch_id: &'a str,
    total: usize,
    completed: usize,
    succeeded: usize,
    failed: usize,
    cancelled: usize,
    source_path: &'a str,
    status: &'a str,
    output_path: Option<&'a str>,
    error: Option<&'a str>,
}

#[derive(Default)]
struct ProgressCounters {
    succeeded: usize,
    failed: usize,
    cancelled: usize,
}

impl ProgressCounters {
    fn record(&mut self, status: &str) {
        match status {
            "success" => self.succeeded += 1,
            "failed" => self.failed += 1,
            "cancelled" => self.cancelled += 1,
            _ => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn execute_batch_command(
    app: AppHandle,
    state: State<'_, BatchTaskState>,
    kind: BatchKind,
    batch_id: String,
    paths: Vec<String>,
    output_dir: Option<String>,
    source_root: Option<String>,
    output_mode: Option<String>,
    max_size_mb: Option<u64>,
) -> Result<BatchOptimizationResult, AppError> {
    if batch_id.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_BATCH_ID",
            "Batch ID cannot be empty.",
        ));
    }

    let cancellation = state.register(&batch_id)?;
    let output_mode = output_mode.unwrap_or_else(|| "directory".to_string());
    let max_size_mb = max_size_mb.unwrap_or(50);
    let task_batch_id = batch_id.clone();

    let task_result = tauri::async_runtime::spawn_blocking(move || {
        let mut counters = ProgressCounters::default();
        let progress_event = kind.progress_event();

        let mut on_progress = |completed: usize, total: usize, item: &BatchFileResult| {
            counters.record(&item.status);
            let event = BatchProgressEvent {
                batch_id: &task_batch_id,
                total,
                completed,
                succeeded: counters.succeeded,
                failed: counters.failed,
                cancelled: counters.cancelled,
                source_path: &item.source_path,
                status: &item.status,
                output_path: item.output_path.as_deref(),
                error: item.error.as_deref(),
            };
            let _ = app.emit(progress_event, event);
        };

        let batch_res = match kind {
            BatchKind::Optimize => optimize_files_with_progress(
                &paths,
                output_dir.as_deref(),
                source_root.as_deref(),
                &output_mode,
                max_size_mb,
                &cancellation,
                &mut on_progress,
            ),
            BatchKind::Simplify => simplify_files_with_progress(
                &paths,
                output_dir.as_deref(),
                source_root.as_deref(),
                &output_mode,
                max_size_mb,
                &cancellation,
                &mut on_progress,
            ),
        }?;

        let successful_pairs: Vec<(&str, &str)> = batch_res
            .results
            .iter()
            .filter(|item| item.status == "success")
            .filter_map(|item| {
                item.output_path
                    .as_deref()
                    .map(|out| (item.source_path.as_str(), out))
            })
            .collect();

        if !successful_pairs.is_empty() {
            let _ = record_batch_from_paths(&app, kind.history_operation(), &successful_pairs);
        }

        Ok(batch_res)
    })
    .await;

    state.remove(&batch_id);

    task_result.map_err(|error| {
        AppError::new(
            "BACKGROUND_TASK_FAILED",
            format!("Batch task failed: {error}"),
        )
    })?
}

#[tauri::command]
pub async fn optimize_local_file(
    path: String,
    max_size_mb: Option<u64>,
) -> Result<OptimizationResult, AppError> {
    let max_size_mb = max_size_mb.unwrap_or(50);

    tauri::async_runtime::spawn_blocking(move || {
        let file = read_text_file(&path, max_size_mb)?;
        optimize(&file.content, &file.extension)
    })
    .await
    .map_err(|error| {
        AppError::new(
            "BACKGROUND_TASK_FAILED",
            format!("Optimization task failed: {error}"),
        )
    })?
}

#[tauri::command]
pub async fn scan_local_folder(path: String) -> Result<Vec<String>, AppError> {
    tauri::async_runtime::spawn_blocking(move || scan_folder(&path))
        .await
        .map_err(|error| {
            AppError::new(
                "BACKGROUND_TASK_FAILED",
                format!("Folder scanning failed: {error}"),
            )
        })?
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_batch_optimization(
    app: AppHandle,
    state: State<'_, BatchTaskState>,
    batch_id: String,
    paths: Vec<String>,
    output_dir: Option<String>,
    source_root: Option<String>,
    output_mode: Option<String>,
    max_size_mb: Option<u64>,
) -> Result<BatchOptimizationResult, AppError> {
    execute_batch_command(
        app,
        state,
        BatchKind::Optimize,
        batch_id,
        paths,
        output_dir,
        source_root,
        output_mode,
        max_size_mb,
    )
    .await
}

#[tauri::command]
pub fn cancel_batch_optimization(
    state: State<'_, BatchTaskState>,
    batch_id: String,
) -> Result<(), AppError> {
    state.cancel(&batch_id)
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn start_batch_simplification(
    app: AppHandle,
    state: State<'_, BatchTaskState>,
    batch_id: String,
    paths: Vec<String>,
    output_dir: Option<String>,
    source_root: Option<String>,
    output_mode: Option<String>,
    max_size_mb: Option<u64>,
) -> Result<BatchOptimizationResult, AppError> {
<<<<<<< HEAD
    if batch_id.trim().is_empty() {
        return Err(AppError::new(
            "INVALID_BATCH_ID",
            "Batch ID cannot be empty.",
        ));
    }

    let output_mode = output_mode.unwrap_or_else(|| "directory".to_string());
    let cancellation = Arc::new(AtomicBool::new(false));

    {
        let mut active = state
            .active
            .lock()
            .map_err(|_| AppError::new("BATCH_STATE_FAILED", "Cannot access batch task state."))?;

        if active.contains_key(&batch_id) {
            return Err(AppError::new(
                "BATCH_ALREADY_RUNNING",
                "A batch with this ID is already running.",
            ));
        }

        active.insert(batch_id.clone(), cancellation.clone());
    }

    let task_batch_id = batch_id.clone();
    let task_app = app.clone();
    let max_size_mb = max_size_mb.unwrap_or(50);

    let task_result = tauri::async_runtime::spawn_blocking(move || {
        let mut progress_results: Vec<BatchFileResult> = Vec::new();

        let batch_res = simplify_files_with_progress(
            &paths,
            output_dir.as_deref(),
            source_root.as_deref(),
            &output_mode,
            max_size_mb,
            &cancellation,
            |completed, total, item| {
                progress_results.push(item.clone());

                let event = create_progress_event(
                    &task_batch_id,
                    total,
                    completed,
                    item,
                    &progress_results,
                );

                let _ = task_app.emit("batch-simplification-progress", event);
            },
        );

        let successful_pairs: Vec<(String, String)> = progress_results
            .iter()
            .filter(|item| item.status == "success")
            .filter_map(|item| {
                item.output_path
                    .as_ref()
                    .map(|out| (item.source_path.clone(), out.clone()))
            })
            .collect();

        if !successful_pairs.is_empty() {
            let _ = record_batch_from_paths(&task_app, "simplify", &successful_pairs);
        }

        batch_res
    })
    .await;

    if let Ok(mut active) = state.active.lock() {
        active.remove(&batch_id);
    }

    task_result.map_err(|error| {
        AppError::new(
            "BACKGROUND_TASK_FAILED",
            format!("Batch simplification task failed: {error}"),
        )
    })?
=======
    execute_batch_command(
        app,
        state,
        BatchKind::Simplify,
        batch_id,
        paths,
        output_dir,
        source_root,
        output_mode,
        max_size_mb,
    )
    .await
>>>>>>> origin/feat/rust-backend
}

#[tauri::command]
pub fn cancel_batch_simplification(
    state: State<'_, BatchTaskState>,
    batch_id: String,
) -> Result<(), AppError> {
    state.cancel(&batch_id)
}
