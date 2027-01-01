use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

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

fn ensure_history_path(history_dir: &Path) -> Result<PathBuf, String> {
    if !history_dir.exists() {
        fs::create_dir_all(history_dir)
            .map_err(|e| format!("Gagal membuat folder data history: {e}"))?;
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(history_dir)
            && meta.is_dir()
            && (meta.permissions().mode() & 0o777) != 0o700
        {
            let _ = fs::set_permissions(history_dir, fs::Permissions::from_mode(0o700));
        }
    }

    Ok(history_dir.join(HISTORY_FILE_NAME))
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
    let parent = path
        .parent()
        .ok_or_else(|| "Folder parent history tidak valid.".to_string())?;

    let temp_file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|e| format!("Gagal membuat file sementara history: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temp_file
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Gagal mengatur izin file history: {e}"))?;
    }

    {
        let mut writer = BufWriter::new(temp_file.as_file());
        serde_json::to_writer(&mut writer, entries)
            .map_err(|e| format!("Gagal serialize history: {e}"))?;
        writer
            .flush()
            .map_err(|e| format!("Gagal flush file history: {e}"))?;
    }

    temp_file
        .as_file()
        .sync_all()
        .map_err(|e| format!("Gagal sinkronisasi file history: {e}"))?;

    temp_file
        .persist(path)
        .map(|_| ())
        .map_err(|e| format!("Gagal menyimpan file history secara atomik: {}", e.error))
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

pub fn record_batch_from_paths_at(
    history_dir: &Path,
    state: &HistoryState,
    operation: &str,
    pairs: &[(&str, &str)],
) -> Result<(), String> {
    if pairs.is_empty() {
        return Ok(());
    }

    let _guard = lock_history(state)?;
    let path = ensure_history_path(history_dir)?;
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

pub fn load_history_at(
    history_dir: &Path,
    state: &HistoryState,
) -> Result<Vec<HistoryEntry>, String> {
    let _guard = lock_history(state)?;
    let path = ensure_history_path(history_dir)?;
    read_entries_unlocked(&path)
}

pub fn append_history_at(
    history_dir: &Path,
    state: &HistoryState,
    payload: AddHistoryPayload,
) -> Result<HistoryEntry, String> {
    let _guard = lock_history(state)?;
    let path = ensure_history_path(history_dir)?;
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

pub fn remove_history_by_id_at(
    history_dir: &Path,
    state: &HistoryState,
    id: &str,
) -> Result<(), String> {
    let _guard = lock_history(state)?;
    let path = ensure_history_path(history_dir)?;
    let mut entries = read_entries_unlocked(&path)?;
    entries.retain(|item| item.id != id);

    write_entries_unlocked(&path, &entries)
}

pub fn clear_all_history_at(history_dir: &Path, state: &HistoryState) -> Result<(), String> {
    let _guard = lock_history(state)?;
    let path = ensure_history_path(history_dir)?;
    write_entries_unlocked(&path, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_payload(name: &str) -> AddHistoryPayload {
        AddHistoryPayload {
            operation: "simplify".to_string(),
            before: HistoryBefore {
                nama_file: name.to_string(),
                lokasi_file: format!("/local/user/{name}"),
                extensi: "js".to_string(),
                ukuran_file: 120,
            },
            after: HistoryAfter {
                nama: name.to_string(),
                lokasi: format!("/local/user/out/{name}"),
                ukuran: 95,
            },
        }
    }

    #[test]
    fn isolates_history_between_user_directories() {
        let user_a = tempfile::tempdir().unwrap();
        let user_b = tempfile::tempdir().unwrap();
        let state = HistoryState::default();

        append_history_at(user_a.path(), &state, sample_payload("a.js")).unwrap();
        append_history_at(user_b.path(), &state, sample_payload("b.js")).unwrap();

        let entries_a = load_history_at(user_a.path(), &state).unwrap();
        let entries_b = load_history_at(user_b.path(), &state).unwrap();

        assert_eq!(entries_a.len(), 1);
        assert_eq!(entries_a[0].before.nama_file, "a.js");
        assert_eq!(entries_b.len(), 1);
        assert_eq!(entries_b[0].before.nama_file, "b.js");
    }

    #[test]
    fn persists_and_clears_history_atomically() {
        let dir = tempfile::tempdir().unwrap();
        let state = HistoryState::default();

        let saved = append_history_at(dir.path(), &state, sample_payload("app.js")).unwrap();
        let loaded = load_history_at(dir.path(), &state).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, saved.id);

        clear_all_history_at(dir.path(), &state).unwrap();
        assert!(load_history_at(dir.path(), &state).unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn enforces_owner_only_permissions_on_unix() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let history_dir = temp.path().join("user-history");
        let state = HistoryState::default();

        append_history_at(&history_dir, &state, sample_payload("secret.js")).unwrap();

        let dir_mode = fs::metadata(&history_dir).unwrap().permissions().mode() & 0o777;
        let file_mode = fs::metadata(history_dir.join(HISTORY_FILE_NAME))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;

        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);
    }
}
