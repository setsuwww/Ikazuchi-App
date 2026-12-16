use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use tauri::{AppHandle, Manager};

use super::result::{AddHistoryPayload, HistoryAfter, HistoryBefore, HistoryEntry, HistoryTime};

const HISTORY_FILE_NAME: &str = "history.json";
const MAX_HISTORY_ITEMS: usize = 500;
static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Default)]
pub struct HistoryState {
    pub lock: Mutex<()>,
}

fn lock_history(state: &HistoryState) -> Result<MutexGuard<'_, ()>, String> {
    state
        .lock
        .lock()
        .map_err(|_| "Gagal mengunci state history".to_string())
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

    let file = File::open(path).map_err(|e| format!("Gagal membaca file history: {e}"))?;
    if file.metadata().map(|meta| meta.len() == 0).unwrap_or(false) {
        return Ok(Vec::new());
    }

    serde_json::from_reader::<_, Vec<HistoryEntry>>(BufReader::new(file))
        .map_err(|e| format!("Format JSON history tidak valid: {e}"))
}

fn write_entries_unlocked(path: &Path, entries: &[HistoryEntry]) -> Result<(), String> {
    let file = File::create(path).map_err(|e| format!("Gagal menyimpan file history: {e}"))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer(&mut writer, entries)
        .map_err(|e| format!("Gagal serialize history: {e}"))?;
    writer
        .flush()
        .map_err(|e| format!("Gagal flush file history: {e}"))
}

fn build_entry(operation: String, before: HistoryBefore, after: HistoryAfter) -> HistoryEntry {
    let waktu = HistoryTime::now();
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    let id = format!("his-{}-{seq}", waktu.timestamp_ms);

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

fn build_entry_from_paths(operation: &str, src_str: &str, out_str: &str) -> Option<HistoryEntry> {
    let source_path = Path::new(src_str);
    let output_path = Path::new(out_str);

    let before_meta = fs::metadata(source_path).ok()?;
    let after_meta = fs::metadata(output_path).ok()?;

    let before = HistoryBefore {
        nama_file: source_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string(),
        lokasi_file: src_str.to_string(),
        extensi: source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase(),
        ukuran_file: before_meta.len(),
    };

    let after = HistoryAfter {
        nama: output_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string(),
        lokasi: out_str.to_string(),
        ukuran: after_meta.len(),
    };

    Some(build_entry(operation.to_string(), before, after))
}

pub fn record_batch_from_paths(
    app: &AppHandle,
    operation: &str,
    pairs: &[(&str, &str)],
) -> Result<(), String> {
    if pairs.is_empty() {
        return Ok(());
    }

    let state = app.state::<HistoryState>();
    let _guard = lock_history(&state)?;

    let path = get_history_path(app)?;
    let existing = read_entries_unlocked(&path)?;

    let mut entries: Vec<HistoryEntry> = pairs
        .iter()
        .rev()
        .filter_map(|&(src, out)| build_entry_from_paths(operation, src, out))
        .collect();

    entries.extend(existing);
    entries.truncate(MAX_HISTORY_ITEMS);

    write_entries_unlocked(&path, &entries)
}

pub fn load_history(app: &AppHandle, state: &HistoryState) -> Result<Vec<HistoryEntry>, String> {
    let _guard = lock_history(state)?;
    let path = get_history_path(app)?;
    read_entries_unlocked(&path)
}

pub fn append_history(
    app: &AppHandle,
    state: &HistoryState,
    payload: AddHistoryPayload,
) -> Result<HistoryEntry, String> {
    let _guard = lock_history(state)?;

    let path = get_history_path(app)?;
    let existing = read_entries_unlocked(&path)?;

    let entry = build_entry(payload.operation, payload.before, payload.after);
    let mut entries = Vec::with_capacity((existing.len() + 1).min(MAX_HISTORY_ITEMS));
    entries.push(entry);
    entries.extend(existing.into_iter().take(MAX_HISTORY_ITEMS - 1));

    write_entries_unlocked(&path, &entries)?;
    entries
        .into_iter()
        .next()
        .ok_or_else(|| "Gagal mengembalikan data history.".to_string())
}

pub fn remove_history_by_id(app: &AppHandle, state: &HistoryState, id: &str) -> Result<(), String> {
    let _guard = lock_history(state)?;

    let path = get_history_path(app)?;
    let mut entries = read_entries_unlocked(&path)?;
    entries.retain(|item| item.id != id);

    write_entries_unlocked(&path, &entries)
}

pub fn clear_all_history(app: &AppHandle, state: &HistoryState) -> Result<(), String> {
    let _guard = lock_history(state)?;
    let path = get_history_path(app)?;
    write_entries_unlocked(&path, &[])
}
