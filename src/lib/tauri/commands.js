import {
  getVirtualFile,
  isTauriRuntime,
  listVirtualFolder,
} from "./runtime.js";
import {
  addHistoryWeb,
  cancelBatchWeb,
  clearHistoryWeb,
  deleteHistoryItemWeb,
  getHistoryWeb,
  optimizeContent,
  runBatchOptimizationWeb,
  runBatchSimplificationWeb,
  simplifyContent,
} from "./web-engine.js";

export async function getAppInfo() {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("get_app_info");
  }

  return {
    name: "Ikazuchi",
    version: "0.1.0",
    engine: "Web",
  };
}

export async function optimizeLocalFile(path, maxSizeMb = 50) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("optimize_local_file", { path, maxSizeMb });
  }

  const entry = getVirtualFile(path);
  if (!entry) {
    throw new Error("File not found in workspace.");
  }

  if (entry.size > maxSizeMb * 1024 * 1024) {
    throw new Error(`File exceeds the maximum size of ${maxSizeMb} MB.`);
  }

  return optimizeContent(entry.content, entry.extension);
}

export async function scanLocalFolder(path) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("scan_local_folder", { path });
  }

  return listVirtualFolder(path);
}

export async function simplifyCode({ code, extension }) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("simplify_code", {
      code,
      extension,
    });
  }

  return simplifyContent(code, extension);
}

export async function startBatchOptimization({
  batchId,
  paths,
  outputDir = null,
  sourceRoot = null,
  outputMode = "directory",
  maxSizeMb = 50,
}) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("start_batch_optimization", {
      batchId,
      paths,
      outputDir,
      sourceRoot,
      outputMode,
      maxSizeMb,
    });
  }

  return await runBatchOptimizationWeb({
    batchId,
    paths,
    outputDir,
    sourceRoot,
    outputMode,
    maxSizeMb,
  });
}

export async function cancelBatchOptimization(batchId) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("cancel_batch_optimization", { batchId });
  }

  cancelBatchWeb(batchId);
}

export async function startBatchSimplification({
  batchId,
  paths,
  outputDir = null,
  sourceRoot = null,
  outputMode = "directory",
  maxSizeMb = 50,
}) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("start_batch_simplification", {
      batchId,
      paths,
      outputDir,
      sourceRoot,
      outputMode,
      maxSizeMb,
    });
  }

  return await runBatchSimplificationWeb({
    batchId,
    paths,
    outputDir,
    sourceRoot,
    outputMode,
    maxSizeMb,
  });
}

export async function cancelBatchSimplification(batchId) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("cancel_batch_simplification", { batchId });
  }

  cancelBatchWeb(batchId);
}

export async function getHistory() {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("get_history");
  }

  return getHistoryWeb();
}

export async function addHistory(payload) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("add_history", { payload });
  }

  return addHistoryWeb(payload);
}

export async function deleteHistoryItem(id) {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("delete_history_item", { id });
  }

  deleteHistoryItemWeb(id);
}

export async function clearHistory() {
  if (isTauriRuntime()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return await invoke("clear_history");
  }

  clearHistoryWeb();
}

export function getHistory() {
  return invoke("get_history");
}

export function addHistory(payload) {
  return invoke("add_history", { payload });
}

export function deleteHistoryItem(id) {
  return invoke("delete_history_item", { id });
}

export function clearHistory() {
  return invoke("clear_history");
}
