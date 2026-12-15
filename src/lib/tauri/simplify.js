import { invoke } from "@tauri-apps/api/core";

export async function simplifyCode(code, extension) {
  if (typeof code !== "string" || !code.trim()) {
    throw new Error("Source code is required.");
  }

  if (!extension) {
    throw new Error("File extension is required.");
  }

  return await invoke("simplify_code", {
    code,
    extension,
  });
}

export async function startBatchSimplification(
  batchId,
  paths,
  outputDir = null,
  sourceRoot = null,
  outputMode = "directory",
  maxSizeMb = 50
) {
  if (!batchId) {
    throw new Error("Batch ID is required.");
  }

  if (!Array.isArray(paths) || paths.length === 0) {
    throw new Error("At least one file must be selected.");
  }

  return await invoke("start_batch_simplification", {
    batchId,
    paths,
    outputDir,
    sourceRoot,
    outputMode,
    maxSizeMb,
  });
}

export async function cancelBatchSimplification(batchId) {
  if (!batchId) {
    throw new Error("Batch ID is required.");
  }

  return await invoke("cancel_batch_simplification", {
    batchId,
  });
}
