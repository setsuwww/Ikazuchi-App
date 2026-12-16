import { computed } from "vue";
import {
  cancelBatchOptimization,
  optimizeLocalFile,
  scanLocalFolder,
  startBatchOptimization,
} from "../lib/tauri/commands";
import { getSettings } from "../lib/tauri/store";
import { formatFileError } from "../lib/utils/format";
import { useBatchProcessor } from "./useBatchProcessor";

export const OPTIMIZER_SUPPORTED_EXTENSIONS = [
  "html",
  "htm",
  "css",
  "js",
  "mjs",
  "cjs",
  "jsx",
  "ts",
  "tsx",
  "json",
  "vue",
  "astro",
  "svelte",
];

export const OPTIMIZER_PROGRESS_EVENT = "batch-optimization-progress";

export function useOptimizer() {
  const batch = useBatchProcessor({
    mode: "optimizer",
    runBatch: startBatchOptimization,
    cancelBatch: cancelBatchOptimization,
    progressEvent: OPTIMIZER_PROGRESS_EVENT,
    scanFolder: scanLocalFolder,
    supportedExtensions: OPTIMIZER_SUPPORTED_EXTENSIONS,
    getMaxSizeMb: async () => {
      const settings = await getSettings();
      return settings.processing.maxFileSize;
    },
    previewFile: optimizeLocalFile,
    outputSuffix: "optimized",
    formatError: formatFileError,
  });

  const { state } = batch;

  const files = computed(() => state.files);
  const sourceRoot = computed(() => state.sourceRoot);
  const outputDir = computed(() => state.outputDir);
  const processing = computed(() => state.processing);
  const cancelling = computed(() => state.cancelling);
  const scanning = computed(() => state.scanning);
  const errorMessage = computed(() => state.errorMessage);
  const successMessage = computed(() => state.successMessage);
  const batchProgress = computed(() => state.batchProgress);
  const batchResult = computed(() => state.batchResult);
  const previewResult = computed(() => state.previewResult);
  const showConfirmModal = computed(() => state.showConfirmModal);

  function startOptimization() {
    batch.startBatch();
  }

  async function confirmOptimization() {
    if (processing.value || !files.value.length) return;
    await batch.executeBatch();
  }

  async function cancelOptimization() {
    await batch.cancelProcessing();
  }

  return {
    files,
    sourceRoot,
    outputDir,
    processing,
    cancelling,
    scanning,
    errorMessage,
    successMessage,
    batchProgress,
    batchResult,
    previewResult,
    showConfirmModal,
    totalFiles: batch.totalFiles,
    canStart: batch.canStart,
    progressPercentage: batch.progressPercentage,
    successfulResults: batch.successfulResults,
    failedResults: batch.failedResults,
    totalOriginalSize: batch.totalOriginalSize,
    totalOptimizedSize: batch.totalOptimizedSize,
    totalSavedBytes: batch.totalSavedBytes,
    totalSavedPercentage: batch.totalSavedPercentage,
    getFileName: batch.getFileName,
    getExtension: batch.getExtension,
    handleBrowseFiles: batch.handleBrowseFiles,
    handleBrowseFolder: batch.handleBrowseFolder,
    removeFile: batch.removeFile,
    clearFiles: batch.clearFiles,
    startOptimization,
    cancelConfirmation: batch.cancelConfirmation,
    confirmOptimization,
    cancelOptimization,
  };
}
