import { computed, reactive, ref, watch } from "vue";
import {
  cancelBatchSimplification,
  scanLocalFolder,
  simplifyCodeCommand,
  startBatchSimplification,
} from "../lib/tauri/commands";
import { readLocalTextFile } from "../lib/tauri/filesystem";
import { getSettings } from "../lib/tauri/store";
import {
  formatFileError,
  getFileExtension,
  getFileName,
} from "../lib/utils/format";
import { useBatchProcessor } from "./useBatchProcessor";

export const SIMPLIFY_SUPPORTED_EXTENSIONS = [
  "js",
  "mjs",
  "cjs",
  "jsx",
  "ts",
  "tsx",
];

const SIMPLIFY_EXTENSION_SET = new Set(SIMPLIFY_SUPPORTED_EXTENSIONS);

const LANGUAGE_LABELS = {
  js: "javascript",
  mjs: "javascript",
  cjs: "javascript",
  jsx: "jsx",
  ts: "typescript",
  tsx: "tsx",
};

function normalizeContent(result) {
  if (typeof result === "string") return result;
  if (typeof result?.content === "string") return result.content;
  if (typeof result?.text === "string") return result.text;
  return "";
}

export function useSimplify() {
  const files = ref([]);
  const activeId = ref("");
  const singleLoading = ref(false);
  const simplifyingAll = ref(false);
  const cancelRequested = ref(false);
  const uiError = ref("");

  const simplifyProgress = reactive({
    completed: 0,
    total: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
  });

  const batch = useBatchProcessor({
    mode: "simplifier",
    runBatch: startBatchSimplification,
    cancelBatch: cancelBatchSimplification,
    progressEvent: "batch-simplification-progress",
    scanFolder: scanLocalFolder,
    supportedExtensions: SIMPLIFY_SUPPORTED_EXTENSIONS,
    getMaxSizeMb: async () => {
      const settings = await getSettings();
      return settings.processing.maxFileSize;
    },
    outputSuffix: "simplified",
    formatError: formatFileError,
  });

  const batchState = batch.state;
  const batchFiles = computed(() => batchState.files);
  const sourceRoot = computed(() => batchState.sourceRoot);
  const outputDir = computed(() => batchState.outputDir);
  const batchProcessing = computed(() => batchState.processing);
  const batchCancelling = computed(() => batchState.cancelling);
  const batchScanning = computed(() => batchState.scanning);
  const batchError = computed(() => batchState.errorMessage);
  const batchSuccess = computed(() => batchState.successMessage);
  const batchProgress = computed(() => batchState.batchProgress);
  const batchResult = computed(() => batchState.batchResult);
  const showConfirmModal = computed(() => batchState.showConfirmModal);

  const activeFile = computed(
    () => files.value.find((file) => file.id === activeId.value) ?? null,
  );

  const canSimplifyActiveFile = computed(() =>
    Boolean(
      activeFile.value &&
        SIMPLIFY_EXTENSION_SET.has(activeFile.value.extension),
    ),
  );

  const isBusy = computed(
    () => simplifyingAll.value || batchProcessing.value,
  );

  const hasSimplifiedFiles = computed(() =>
    files.value.some((file) => Boolean(file.simplifiedContent)),
  );

  const displayProgress = computed(() => {
    if (batchProcessing.value || batchProgress.value.completed > 0) {
      return {
        active: batchProcessing.value,
        percentage: batch.progressPercentage.value,
        completed: batchProgress.value.completed,
        total: batchProgress.value.total,
        succeeded: batchProgress.value.succeeded,
        failed: batchProgress.value.failed,
        cancelled: batchProgress.value.cancelled,
        sourcePath: batchProgress.value.sourcePath,
      };
    }

    const total = simplifyProgress.total || 1;
    return {
      active: simplifyingAll.value,
      percentage: Math.round((simplifyProgress.completed / total) * 100),
      completed: simplifyProgress.completed,
      total: simplifyProgress.total,
      succeeded: simplifyProgress.succeeded,
      failed: simplifyProgress.failed,
      cancelled: simplifyProgress.cancelled,
      sourcePath: simplifyProgress.sourcePath,
    };
  });

  const summaryOriginalSize = computed(() =>
    batchResult.value
      ? batch.totalOriginalSize.value
      : files.value.reduce((sum, file) => sum + (file.originalSize || 0), 0),
  );

  const summarySimplifiedSize = computed(() =>
    batchResult.value
      ? batch.totalOptimizedSize.value
      : files.value.reduce(
          (sum, file) => sum + (file.simplifiedSize || file.originalSize || 0),
          0,
        ),
  );

  const summarySavedBytes = computed(() =>
    batchResult.value
      ? batch.totalSavedBytes.value
      : Math.max(0, summaryOriginalSize.value - summarySimplifiedSize.value),
  );

  const summarySavedPercentage = computed(() => {
    if (!summaryOriginalSize.value) return 0;
    return (summarySavedBytes.value / summaryOriginalSize.value) * 100;
  });

  watch(
    batchFiles,
    async (paths) => {
      const pathSet = new Set(paths);
      files.value = files.value.filter((file) => pathSet.has(file.path));

      if (
        activeId.value &&
        !files.value.some((file) => file.id === activeId.value)
      ) {
        activeId.value = files.value[0]?.id ?? "";
      }

      for (const path of paths) {
        if (files.value.some((file) => file.path === path)) continue;

        const name = getFileName(path);
        const extension = getFileExtension(name);
        if (!SIMPLIFY_EXTENSION_SET.has(extension)) continue;

        try {
          const rawContent = await readLocalTextFile(path);
          if (!batchFiles.value.includes(path)) continue;

          const content = normalizeContent(rawContent);
          const entry = {
            id: crypto.randomUUID(),
            path,
            name,
            extension,
            language: LANGUAGE_LABELS[extension] ?? "javascript",
            originalContent: content,
            content,
            simplifiedContent: "",
            originalSize: new Blob([content]).size,
            simplifiedSize: 0,
            status: "idle",
            error: "",
            modified: false,
          };

          files.value.push(entry);
          if (!activeId.value) {
            activeId.value = entry.id;
          }
        } catch (error) {
          uiError.value = formatFileError(error);
        }
      }
    },
    { deep: true },
  );

  function handleSelectFile(id) {
    activeId.value = id;
  }

  function handleRemoveFile(file) {
    batch.removeFile(file.path);
  }

  function handleClearAll() {
    batch.clearFiles();
    uiError.value = "";
    Object.assign(simplifyProgress, {
      completed: 0,
      total: 0,
      succeeded: 0,
      failed: 0,
      cancelled: 0,
      sourcePath: "",
    });
  }

  function handleSourceChange(value) {
    if (!activeFile.value) return;
    activeFile.value.content = value;
    activeFile.value.originalSize = new Blob([value]).size;
    activeFile.value.modified = value !== activeFile.value.originalContent;
  }

  function handleSimplifiedChange(value) {
    if (!activeFile.value) return;
    activeFile.value.simplifiedContent = value;
    activeFile.value.simplifiedSize = new Blob([value]).size;
  }

  function handleResetActive() {
    if (!activeFile.value) return;
    activeFile.value.content = activeFile.value.originalContent;
    activeFile.value.originalSize = new Blob([
      activeFile.value.originalContent,
    ]).size;
    activeFile.value.modified = false;
  }

  async function handleSimplifyActive() {
    if (!activeFile.value || !activeFile.value.content.trim()) return;
    if (!canSimplifyActiveFile.value || singleLoading.value || isBusy.value) {
      return;
    }

    singleLoading.value = true;
    uiError.value = "";
    activeFile.value.status = "simplifying";

    try {
      const result = await simplifyCodeCommand(
        activeFile.value.content,
        activeFile.value.extension,
      );
      if (!result?.success) throw new Error("Simplification failed.");

      activeFile.value.simplifiedContent = result.simplifiedCode;
      activeFile.value.simplifiedSize = new Blob([result.simplifiedCode]).size;
      activeFile.value.status = "simplified";
      activeFile.value.error = "";
    } catch (error) {
      const msg = formatFileError(error);
      activeFile.value.status = "error";
      activeFile.value.error = msg;
      uiError.value = msg;
    } finally {
      singleLoading.value = false;
    }
  }

  function handleApplyActive() {
    if (!activeFile.value || !activeFile.value.simplifiedContent) return;
    activeFile.value.content = activeFile.value.simplifiedContent;
    activeFile.value.modified =
      activeFile.value.content !== activeFile.value.originalContent;
    activeFile.value.status = "applied";
  }

  async function handleSimplifyAll() {
    if (!files.value.length || isBusy.value) return;

    simplifyingAll.value = true;
    cancelRequested.value = false;
    uiError.value = "";

    Object.assign(simplifyProgress, {
      completed: 0,
      total: files.value.length,
      succeeded: 0,
      failed: 0,
      cancelled: 0,
      sourcePath: "",
    });

    for (const file of files.value) {
      if (cancelRequested.value) {
        simplifyProgress.cancelled += 1;
        simplifyProgress.completed += 1;
        continue;
      }

      simplifyProgress.sourcePath = file.path;
      file.status = "simplifying";

      try {
        const result = await simplifyCodeCommand(file.content, file.extension);
        if (!result?.success) throw new Error("Simplification failed.");

        file.simplifiedContent = result.simplifiedCode;
        file.simplifiedSize = new Blob([result.simplifiedCode]).size;
        file.status = "simplified";
        file.error = "";
        simplifyProgress.succeeded += 1;
      } catch (error) {
        file.status = "error";
        file.error = formatFileError(error);
        simplifyProgress.failed += 1;
      }

      simplifyProgress.completed += 1;
    }

    simplifyProgress.sourcePath = "";
    simplifyingAll.value = false;
  }

  function handleApplyAll() {
    if (!files.value.length || isBusy.value) return;

    for (const file of files.value) {
      if (file.simplifiedContent) {
        file.content = file.simplifiedContent;
        file.modified = file.content !== file.originalContent;
        file.status = "applied";
      }
    }

    batch.startBatch();
  }

  async function handleConfirmExport() {
    if (batchProcessing.value || !batchFiles.value.length) return;
    await batch.executeBatch();
  }

  async function handleCancelActiveRun() {
    if (simplifyingAll.value) {
      cancelRequested.value = true;
    } else if (batchProcessing.value) {
      await batch.cancelProcessing();
    }
  }

  return {
    files,
    activeId,
    activeFile,
    singleLoading,
    simplifyingAll,
    uiError,
    batchFiles,
    sourceRoot,
    outputDir,
    batchProcessing,
    batchCancelling,
    batchScanning,
    batchError,
    batchSuccess,
    batchResult,
    showConfirmModal,
    totalFiles: batch.totalFiles,
    successfulResults: batch.successfulResults,
    failedResults: batch.failedResults,
    canSimplifyActiveFile,
    isBusy,
    hasSimplifiedFiles,
    displayProgress,
    summaryOriginalSize,
    summarySimplifiedSize,
    summarySavedBytes,
    summarySavedPercentage,
    handleBrowseFiles: batch.handleBrowseFiles,
    handleBrowseFolder: batch.handleBrowseFolder,
    cancelConfirmation: batch.cancelConfirmation,
    handleSelectFile,
    handleRemoveFile,
    handleClearAll,
    handleSourceChange,
    handleSimplifiedChange,
    handleResetActive,
    handleSimplifyActive,
    handleApplyActive,
    handleSimplifyAll,
    handleApplyAll,
    handleConfirmExport,
    handleCancelActiveRun,
  };
}
