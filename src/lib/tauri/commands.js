import { invoke } from "@tauri-apps/api/core";

export function getAppInfo() {
  return invoke("get_app_info");
}

export function optimizeLocalFile(path, maxSizeMb = 50) {
  return invoke("optimize_local_file", { path, maxSizeMb });
}

export function scanLocalFolder(path) {
  return invoke("scan_local_folder", { path });
}

export function simplifyCode({ code, extension }) {
  return invoke("simplify_code", {
    code,
    extension,
  });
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
