
import { invoke } from "@tauri-apps/api/core";

export async function optimizeLocalFile(path, maxSizeMb = 50) {
  if (!path) {
    throw new Error("File path is required.");
  }

  return await invoke("optimize_local_file", {
    path,
    maxSizeMb,
  });
}

export async function startBatchOptimization(batchId, paths, outputDir, maxSizeMb = 50) {
  if (!batchId) {
    throw new Error("Batch ID is required.");
  }

  if (!Array.isArray(paths) || paths.length === 0) {
    throw new Error("At least one file must be selected.");
  }

  if (!outputDir) {
    throw new Error("Output directory is required.");
  }

  return await invoke("start_batch_optimization", {
    batchId, paths, outputDir, maxSizeMb,
  });
}

export async function cancelBatchOptimization(batchId) {
  if (!batchId) { throw new Error("Batch ID is required.")}

  return await invoke("cancel_batch_optimization", {
    batchId,
  });
}
