import { computed, markRaw, onBeforeUnmount, onMounted } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { listen } from "@tauri-apps/api/event";

import { useBatchProcessorStore } from "../stores/batchProcessor";
import { pickFiles, pickFolder } from "../lib/tauri/file-picker";
import {
  formatFileError,
  getFileExtension,
  getFileName,
  getFilesOutputPath,
  getFolderOutputPath,
  getParentPath,
} from "../lib/utils/format";
import { throttle } from "../lib/utils/timing";

function createBatchId() {
  return crypto.randomUUID();
}

export function useBatchProcessor(options) {
  const {
    mode,
    runBatch,
    cancelBatch,
    progressEvent,
    scanFolder,
    supportedExtensions = [],
    getMaxSizeMb = async () => 50,
    previewFile,
    outputSuffix = "optimized",
    formatError = formatFileError,
    onBatchComplete,
    registerDropListener = true,
  } = options;

  const store = useBatchProcessorStore();
  const state = store.getContext(mode);

  const supported = new Set(
    supportedExtensions.map((extension) =>
      extension.toLowerCase().replace(/^\./, ""),
    ),
  );

  let unlistenProgress = null;
  let unlistenDrop = null;
  let disposed = false;

  const totalFiles = computed(() => state.files.length);

  const canStart = computed(
    () =>
      state.files.length > 0 &&
      Boolean(state.outputDir) &&
      !state.processing &&
      !state.scanning,
  );

  const progressPercentage = computed(() => {
    if (!state.batchProgress.total) return 0;

    return Math.min(
      100,
      Math.round(
        (state.batchProgress.completed / state.batchProgress.total) * 100,
      ),
    );
  });

  const successfulResults = computed(() =>
    (state.batchResult?.results ?? []).filter(
      (item) => item.status === "success",
    ),
  );

  const failedResults = computed(() =>
    (state.batchResult?.results ?? []).filter(
      (item) => item.status === "failed",
    ),
  );

  const cancelledResults = computed(() =>
    (state.batchResult?.results ?? []).filter(
      (item) => item.status === "cancelled",
    ),
  );

  const totalOriginalSize = computed(() =>
    successfulResults.value.reduce(
      (total, item) => total + (item.originalSize ?? 0),
      0,
    ),
  );

  const totalOptimizedSize = computed(() =>
    successfulResults.value.reduce(
      (total, item) => total + (item.optimizedSize ?? 0),
      0,
    ),
  );

  const totalSavedBytes = computed(() =>
    successfulResults.value.reduce(
      (total, item) => total + (item.savedBytes ?? 0),
      0,
    ),
  );

  const totalSavedPercentage = computed(() => {
    if (!totalOriginalSize.value) return 0;
    return (totalSavedBytes.value / totalOriginalSize.value) * 100;
  });

  function resetResults() {
    store.resetResults(mode);
  }

  function isSupportedFile(path) {
    return supported.has(getFileExtension(path));
  }

  function updateOutputForFiles() {
    if (!state.sourceRoot) {
      state.outputDir = getFilesOutputPath(state.files, outputSuffix);
    }
  }

  function addFiles(paths) {
    if (state.processing) return;

    const existing = new Set(state.files);
    const newPaths = [];

    for (const path of paths) {
      if (!path.trim() || !isSupportedFile(path) || existing.has(path)) {
        continue;
      }

      existing.add(path);
      newPaths.push(path);
    }

    if (!newPaths.length) return;

    state.files = [...state.files, ...newPaths];
    updateOutputForFiles();
    resetResults();
  }

  function applyScannedFolderPaths(folderPath, scannedPaths) {
    const existing = new Set(state.files);
    const newPaths = [];

    for (const path of scannedPaths) {
      if (!isSupportedFile(path) || existing.has(path)) continue;
      existing.add(path);
      newPaths.push(path);
    }

    if (!newPaths.length) return 0;

    state.files = [...state.files, ...newPaths];

    if (!state.sourceRoot && state.files.length === newPaths.length) {
      state.sourceRoot = folderPath;
      state.outputDir = getFolderOutputPath(folderPath, outputSuffix);
    } else {
      state.sourceRoot = "";
      updateOutputForFiles();
    }

    resetResults();
    return newPaths.length;
  }

  async function addFolder(folderPath) {
    if (!folderPath || state.processing || state.scanning) return;

    state.scanning = true;
    state.errorMessage = "";

    try {
      const scannedPaths = await scanFolder(folderPath);
      if (!Array.isArray(scannedPaths)) {
        throw new Error("Folder scanner returned an invalid result.");
      }

      const added = applyScannedFolderPaths(folderPath, scannedPaths);
      if (!added) {
        state.errorMessage =
          "No supported source files were found in this folder.";
      }
    } catch (error) {
      state.errorMessage = formatError(error);
    } finally {
      state.scanning = false;
    }
  }

  async function handleDroppedPaths(paths) {
    if (!paths.length || state.processing || state.scanning) return;

    state.scanning = true;
    state.errorMessage = "";

    try {
      for (const path of paths) {
        if (state.processing) break;

        try {
          const scannedPaths = await scanFolder(path);
          if (!Array.isArray(scannedPaths)) {
            throw new Error("Invalid folder scan result.");
          }
          applyScannedFolderPaths(path, scannedPaths);
        } catch {
          addFiles([path]);
        }
      }
    } finally {
      state.scanning = false;
    }
  }

  async function handleBrowseFiles() {
    if (state.processing || state.scanning) return;

    try {
      const paths = await pickFiles();
      if (!paths?.length) return;

      state.sourceRoot = "";
      addFiles(paths);
      updateOutputForFiles();
    } catch (error) {
      state.errorMessage = formatError(error);
    }
  }

  async function handleBrowseFolder() {
    if (state.processing || state.scanning) return;

    try {
      const folderPath = await pickFolder();
      if (folderPath) {
        await addFolder(folderPath);
      }
    } catch (error) {
      state.errorMessage = formatError(error);
    }
  }

  function removeFile(path) {
    if (state.processing) return;

    state.files = state.files.filter((item) => item !== path);

    if (!state.files.length) {
      state.sourceRoot = "";
      state.outputDir = "";
    } else {
      updateOutputForFiles();
    }

    resetResults();
  }

  function clearFiles() {
    if (state.processing) return;

    state.files = [];
    state.sourceRoot = "";
    state.outputDir = "";
    resetResults();
  }

  function setOutputDir(path) {
    if (state.processing) return;
    state.outputDir = path || "";
  }

  function startBatch() {
    if (!canStart.value) return;

    state.errorMessage = "";
    state.successMessage = "";
    state.showConfirmModal = true;
  }

  function cancelConfirmation() {
    if (state.processing) return;
    state.showConfirmModal = false;
  }

  function commitProgress(payload) {
    if (!payload || payload.batchId !== state.batchId) return;

    state.batchProgress = {
      total: payload.total ?? state.batchProgress.total,
      completed: payload.completed ?? 0,
      succeeded: payload.succeeded ?? 0,
      failed: payload.failed ?? 0,
      cancelled: payload.cancelled ?? 0,
      sourcePath: payload.sourcePath ?? "",
      status: payload.status ?? "processing",
      outputPath: payload.outputPath ?? null,
      error: payload.error ?? null,
    };
  }

  // Throttle event progress dari Rust (maks ~16fps) agar UI tidak re-render berlebihan pada batch besar
  const handleProgress = throttle(commitProgress, 60);

  async function setupProgressListener() {
    const unlisten = await listen(progressEvent, (event) =>
      handleProgress(event.payload),
    );

    if (disposed) {
      unlisten();
      return;
    }

    unlistenProgress = unlisten;
  }

  async function setupDropListener() {
    if (!registerDropListener) return;

    const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type !== "drop") return;
      void handleDroppedPaths(event.payload.paths);
    });

    if (disposed) {
      unlisten();
      return;
    }

    unlistenDrop = unlisten;
  }

  async function setupListeners() {
    if (!isTauri()) return;

    try {
      await Promise.all([setupProgressListener(), setupDropListener()]);
    } catch (error) {
      state.errorMessage = formatError(error);
      console.error(`Failed to initialize ${mode} listeners:`, error);
    }
  }

  async function executeBatch() {
    if (state.processing || !state.files.length || !state.outputDir) return;

    state.processing = true;
    state.cancelling = false;
    state.showConfirmModal = false;

    state.errorMessage = "";
    state.successMessage = "";
    resetResults();

    const currentBatchId = createBatchId();
    state.batchId = currentBatchId;
    state.batchProgress.total = state.files.length;
    state.batchProgress.status = "processing";

    try {
      const maxSizeMb = await getMaxSizeMb();

      if (state.files.length === 1 && previewFile) {
        const preview = await previewFile(state.files[0], maxSizeMb);
        state.previewResult = preview ? markRaw(preview) : null;
      }

      const result = await runBatch({
        batchId: currentBatchId,
        paths: [...state.files],
        outputDir: state.outputDir,
        sourceRoot: state.sourceRoot || null,
        outputMode: state.sourceRoot ? "preserve_structure" : "directory",
        maxSizeMb,
      });

      handleProgress.cancel();
      state.batchResult = result ? markRaw(result) : null;

      const succeeded = result.succeeded ?? 0;
      const failed = result.failed ?? 0;
      const cancelled = result.cancelled ?? 0;

      state.batchProgress = {
        ...state.batchProgress,
        total: result.totalFiles ?? state.files.length,
        completed: succeeded + failed + cancelled,
        succeeded,
        failed,
        cancelled,
        status: cancelled > 0 ? "cancelled" : "completed",
      };

      if (failed > 0) {
        state.successMessage = `Batch completed: ${succeeded} succeeded, ${failed} failed.`;
      } else if (cancelled > 0) {
        state.successMessage = `Batch cancelled: ${succeeded} files processed successfully.`;
      } else {
        state.successMessage = "Processing completed successfully.";
      }

      if (onBatchComplete) {
        await onBatchComplete(result);
      }
    } catch (error) {
      state.errorMessage = formatError(error);
    } finally {
      state.processing = false;
      state.cancelling = false;
    }
  }

  async function cancelProcessing() {
    if (!state.processing || !state.batchId || state.cancelling) return;

    state.cancelling = true;

    try {
      await cancelBatch(state.batchId);
    } catch (error) {
      state.errorMessage = formatError(error);
      state.cancelling = false;
    }
  }

  onMounted(() => {
    void setupListeners();
  });

  onBeforeUnmount(() => {
    disposed = true;
    handleProgress.cancel();
    unlistenProgress?.();
    unlistenDrop?.();
    unlistenProgress = null;
    unlistenDrop = null;
  });

  return {
    state,
    totalFiles,
    canStart,
    progressPercentage,
    successfulResults,
    failedResults,
    cancelledResults,
    totalOriginalSize,
    totalOptimizedSize,
    totalSavedBytes,
    totalSavedPercentage,
    getFileName,
    getExtension: getFileExtension,
    isSupportedFile,
    getParentPath,
    getFolderOutputPath,
    getFilesOutputPath,
    addFiles,
    addFolder,
    handleDroppedPaths,
    handleBrowseFiles,
    handleBrowseFolder,
    removeFile,
    clearFiles,
    setOutputDir,
    resetResults,
    startBatch,
    cancelConfirmation,
    executeBatch,
    cancelProcessing,
  };
}
