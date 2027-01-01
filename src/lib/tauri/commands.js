import { invoke, isTauri } from "@tauri-apps/api/core";

const BROWSER_HISTORY_KEY = "ikazuchi.history";

function readBrowserHistory() {
  if (typeof localStorage === "undefined") return [];

  try {
    const raw = localStorage.getItem(BROWSER_HISTORY_KEY);
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

function writeBrowserHistory(entries) {
  if (typeof localStorage === "undefined") return;

  try {
    localStorage.setItem(BROWSER_HISTORY_KEY, JSON.stringify(entries));
  } catch {
    // Ignore storage quota errors in browser preview.
  }
}

export async function getAppInfo() {
  if (!isTauri()) {
    return {
      name: "Ikazuchi",
      version: "0.1.0",
      engine: "Web Preview",
    };
  }

  return invoke("get_app_info");
}

export function optimizeLocalFile(path, maxSizeMb = 50) {
  return invoke("optimize_local_file", { path, maxSizeMb });
}

export function scanLocalFolder(path) {
  return invoke("scan_local_folder", { path });
}

const MAX_INLINE_SIMPLIFY_BYTES = 50 * 1024 * 1024;

export function simplifyCodeCommand(code, extension) {
  if (typeof code !== "string" || !code.trim()) {
    return Promise.reject(new Error("Source code is required."));
  }

  if (new Blob([code]).size > MAX_INLINE_SIMPLIFY_BYTES) {
    return Promise.reject(new Error("Source code exceeds the 50 MB size limit."));
  }

  if (!extension) {
    return Promise.reject(new Error("File extension is required."));
  }

  if (!isTauri()) {
    return Promise.reject(
      new Error(
        "The Rust AST analysis engine is unavailable in browser preview. Run Ikazuchi Desktop (`npm run tauri dev`) or the CLI (`ikz simplify`).",
      ),
    );
  }

  return invoke("simplify_code", { code, extension });
}

export function startBatchOptimization({
  batchId,
  paths,
  outputDir = null,
  sourceRoot = null,
  outputMode = "directory",
  maxSizeMb = 50,
}) {
  return invoke("start_batch_optimization", {
    batchId,
    paths,
    outputDir,
    sourceRoot,
    outputMode,
    maxSizeMb,
  });
}

export function cancelBatchOptimization(batchId) {
  return invoke("cancel_batch_optimization", { batchId });
}

export function startBatchSimplification({
  batchId,
  paths,
  outputDir = null,
  sourceRoot = null,
  outputMode = "directory",
  maxSizeMb = 50,
}) {
  return invoke("start_batch_simplification", {
    batchId,
    paths,
    outputDir,
    sourceRoot,
    outputMode,
    maxSizeMb,
  });
}

export function cancelBatchSimplification(batchId) {
  return invoke("cancel_batch_simplification", { batchId });
}

export async function getHistory() {
  if (!isTauri()) {
    return readBrowserHistory();
  }

  return invoke("get_history");
}

export async function addHistory(payload) {
  if (!isTauri()) {
    const entries = readBrowserHistory();
    const now = new Date();
    const beforeSize = Number(payload?.before?.ukuranFile ?? 0);
    const afterSize = Number(payload?.after?.ukuran ?? 0);
    const savedBytes = beforeSize - afterSize;
    const savedPercentage =
      beforeSize > 0 ? (savedBytes / beforeSize) * 100 : 0;

    const entry = {
      id: `his-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
      operation: payload?.operation ?? "optimize",
      before: payload?.before ?? {},
      after: payload?.after ?? {},
      savedBytes,
      savedPercentage,
      waktu: {
        timestampMs: now.getTime(),
        tanggal: now.toISOString().slice(0, 10),
        waktu: now.toTimeString().slice(0, 8),
        jam: now.getHours(),
        menit: now.getMinutes(),
        detik: now.getSeconds(),
      },
    };

    writeBrowserHistory([entry, ...entries].slice(0, 500));
    return entry;
  }

  return invoke("add_history", { payload });
}

export async function deleteHistoryItem(id) {
  if (!isTauri()) {
    writeBrowserHistory(
      readBrowserHistory().filter((item) => item.id !== id),
    );
    return;
  }

  return invoke("delete_history_item", { id });
}

export async function clearHistory() {
  if (!isTauri()) {
    writeBrowserHistory([]);
    return;
  }

  return invoke("clear_history");
}
