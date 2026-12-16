#[allow(clippy::module_inception)]
mod history;
mod result;

pub use history::{
    HistoryState, append_history, clear_all_history, load_history, record_batch_from_paths,
    remove_history_by_id,
};
pub use result::{AddHistoryPayload, HistoryEntry};
