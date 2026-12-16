use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use tauri::{AppHandle, Manager};

use super::result::{AddHistoryPayload, HistoryAfter, HistoryBefore, HistoryEntry, HistoryTime};

const HISTORY_FILE_NAME: &str = "history.json";
const MAX_HISTORY_ITEMS: usize = 500;

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct HistoryState {
    pub lock: Mutex<()>,
}

fn get_history_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Gagal mengambil app_data_dir: {e}"))?;

    if !dir.exists() {
        fs::create_dir_all(&dir).map_err(|e| format!("Gagal membuat folder data history: {e}"))?;
    }

    Ok(dir.join(HISTORY_FILE_NAME))
}

fn read_entries_unlocked(path: &Path) -> Result<Vec<HistoryEntry>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let raw = fs::read_to_string(path).map_err(|e| format!("Gagal membaca file history: {e}"))?;

    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }

    serde_json::from_str::<Vec<HistoryEntry>>(&raw)
        .map_err(|e| format!("Format JSON history tidak valid: {e}"))
}

fn write_entries_unlocked(path: &Path, entries: &[HistoryEntry]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(entries)
        .map_err(|e| format!("Gagal serialize history: {e}"))?;

    fs::write(path, json).map_err(|e| format!("Gagal menyimpan file history: {e}"))
}

fn build_entry(operation: String, before: HistoryBefore, after: HistoryAfter) -> HistoryEntry {
    let waktu = HistoryTime::now();
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let id = format!("his-{}-{}", waktu.timestamp_ms, seq);

    let saved_bytes = (before.ukuran_file as i64) - (after.ukuran as i64);
    let saved_percentage = if before.ukuran_file > 0 {
        (saved_bytes as f64 / before.ukuran_file as f64) * 100.0
    } else {
        0.0
    };

    HistoryEntry {
        id,
        operation,
        before,
        after,
        saved_bytes,
        saved_percentage,
        waktu,
    }
}

pub fn record_batch_from_paths(
    app: &AppHandle,
    operation: &str,
    pairs: &[(String, String)],
) -> Result<(), String> {
    if pairs.is_empty() {
        return Ok(());
    }

    let state = app.state::<HistoryState>();
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())?;

    let path = get_history_path(app)?;
    let mut entries = read_entries_unlocked(&path)?;

    for (src_str, out_str) in pairs {
        let source_path = Path::new(src_str);
        let output_path = Path::new(out_str);

        let Ok(before_meta) = fs::metadata(source_path) else {
            continue;
        };
        let Ok(after_meta) = fs::metadata(output_path) else {
            continue;
        };

        let before = HistoryBefore {
            nama_file: source_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string(),
            lokasi_file: source_path.to_string_lossy().to_string(),
            extensi: source_path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or_default()
                .to_lowercase(),
            ukuran_file: before_meta.len(),
        };

        let after = HistoryAfter {
            nama: output_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string(),
            lokasi: output_path.to_string_lossy().to_string(),
            ukuran: after_meta.len(),
        };

        let entry = build_entry(operation.to_string(), before, after);
        entries.insert(0, entry);
    }

    if entries.len() > MAX_HISTORY_ITEMS {
        entries.truncate(MAX_HISTORY_ITEMS);
    }

    write_entries_unlocked(&path, &entries)
}

pub fn load_history(app: &AppHandle, state: &HistoryState) -> Result<Vec<HistoryEntry>, String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())?;

    let path = get_history_path(app)?;
    read_entries_unlocked(&path)
}

pub fn append_history(
    app: &AppHandle,
    state: &HistoryState,
    payload: AddHistoryPayload,
) -> Result<HistoryEntry, String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())?;

    let path = get_history_path(app)?;
    let mut entries = read_entries_unlocked(&path)?;

    let entry = build_entry(payload.operation, payload.before, payload.after);

    // Masukkan data terbaru di urutan paling atas
    entries.insert(0, entry.clone());
    if entries.len() > MAX_HISTORY_ITEMS {
        entries.truncate(MAX_HISTORY_ITEMS);
    }

    write_entries_unlocked(&path, &entries)?;
    Ok(entry)
}

/// Helper untuk dipanggil langsung dari engine Rust (Optimizer / Simplifier)
pub fn record_from_paths(
    app: &AppHandle,
    operation: &str,
    source_path: &Path,
    output_path: &Path,
) -> Result<HistoryEntry, String> {
    let state = app.state::<HistoryState>();

    let before_meta =
        fs::metadata(source_path).map_err(|e| format!("Gagal baca metadata before: {e}"))?;
    let after_meta =
        fs::metadata(output_path).map_err(|e| format!("Gagal baca metadata after: {e}"))?;

    let before = HistoryBefore {
        nama_file: source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string(),
        lokasi_file: source_path.to_string_lossy().to_string(),
        extensi: source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_lowercase(),
        ukuran_file: before_meta.len(),
    };

    let after = HistoryAfter {
        nama: output_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string(),
        lokasi: output_path.to_string_lossy().to_string(),
        ukuran: after_meta.len(),
    };

    append_history(
        app,
        &state,
        AddHistoryPayload {
            operation: operation.to_string(),
            before,
            after,
        },
    )
}

pub fn remove_history_by_id(app: &AppHandle, state: &HistoryState, id: &str) -> Result<(), String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())?;

    let path = get_history_path(app)?;
    let mut entries = read_entries_unlocked(&path)?;
    entries.retain(|item| item.id != id);

    write_entries_unlocked(&path, &entries)
}

pub fn clear_all_history(app: &AppHandle, state: &HistoryState) -> Result<(), String> {
    let _guard = state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())?;

    let path = get_history_path(app)?;
    write_entries_unlocked(&path, &[])
}
