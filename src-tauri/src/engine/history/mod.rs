#[allow(clippy::module_inception)]
mod tauri;

pub use ikazuchi_core::history::{AddHistoryPayload, HistoryEntry, HistoryState};

pub use self::tauri::{
    append_history, clear_all_history, load_history, record_batch_from_paths, remove_history_by_id,
};
