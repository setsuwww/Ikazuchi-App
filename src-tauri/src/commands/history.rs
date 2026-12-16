use tauri::{AppHandle, State};

use crate::engine::history::{
    AddHistoryPayload, HistoryEntry, HistoryState, append_history, clear_all_history, load_history,
    remove_history_by_id,
};

#[tauri::command]
pub fn get_history(
    app: AppHandle,
    state: State<'_, HistoryState>,
) -> Result<Vec<HistoryEntry>, String> {
    load_history(&app, &state)
}

#[tauri::command]
pub fn add_history(
    app: AppHandle,
    state: State<'_, HistoryState>,
    payload: AddHistoryPayload,
) -> Result<HistoryEntry, String> {
    append_history(&app, &state, payload)
}

#[tauri::command]
pub fn delete_history_item(
    app: AppHandle,
    state: State<'_, HistoryState>,
    id: String,
) -> Result<(), String> {
    remove_history_by_id(&app, &state, &id)
}

#[tauri::command]
pub fn clear_history(app: AppHandle, state: State<'_, HistoryState>) -> Result<(), String> {
    clear_all_history(&app, &state)
}
