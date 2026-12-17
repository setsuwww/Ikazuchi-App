use std::path::PathBuf;

use tauri::{AppHandle, Manager};

pub use ikazuchi_core::history::{AddHistoryPayload, HistoryEntry, HistoryState};
use ikazuchi_core::history::{
    append_history_at, clear_all_history_at, load_history_at, record_batch_from_paths_at,
    remove_history_by_id_at,
};

fn resolve_app_history_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("Gagal mengambil app_data_dir: {e}"))
}

pub fn record_batch_from_paths(
    app: &AppHandle,
    operation: &str,
    pairs: &[(&str, &str)],
) -> Result<(), String> {
    let dir = resolve_app_history_dir(app)?;
    let state = app.state::<HistoryState>();
    record_batch_from_paths_at(&dir, &state, operation, pairs)
}

pub fn load_history(app: &AppHandle, state: &HistoryState) -> Result<Vec<HistoryEntry>, String> {
    let dir = resolve_app_history_dir(app)?;
    load_history_at(&dir, state)
}

pub fn append_history(
    app: &AppHandle,
    state: &HistoryState,
    payload: AddHistoryPayload,
) -> Result<HistoryEntry, String> {
    let dir = resolve_app_history_dir(app)?;
    append_history_at(&dir, state, payload)
}

pub fn remove_history_by_id(app: &AppHandle, state: &HistoryState, id: &str) -> Result<(), String> {
    let dir = resolve_app_history_dir(app)?;
    remove_history_by_id_at(&dir, state, id)
}

pub fn clear_all_history(app: &AppHandle, state: &HistoryState) -> Result<(), String> {
    let dir = resolve_app_history_dir(app)?;
    clear_all_history_at(&dir, state)
}
