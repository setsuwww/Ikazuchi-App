import { computed, onBeforeUnmount, reactive, ref, shallowRef, triggerRef, watch } from "vue";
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
import { throttle } from "../lib/utils/timing";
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

function getByteLength(text) {
  return new Blob([text]).size;
}

export function useSimplify() {
  // shallowRef mencegah deep proxy pada object file yang berisi string source & simplified berukuran besar
  const files = shallowRef([]);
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

  const commitSimplifyProgress = throttle((snapshot) => {
    Object.assign(simplifyProgress, snapshot);
  }, 50);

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

  watch(batchFiles, async (paths) => {
    const pathSet = new Set(paths);
    let nextFiles = files.value.filter((file) => pathSet.has(file.path));
    const existingPathSet = new Set(nextFiles.map((file) => file.path));

    if (
      activeId.value &&
      !nextFiles.some((file) => file.id === activeId.value)
    ) {
      activeId.value = nextFiles[0]?.id ?? "";
    }

    let changed = nextFiles.length !== files.value.length;

    for (const path of paths) {
      if (existingPathSet.has(path)) continue;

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
          originalSize: getByteLength(content),
          simplifiedSize: 0,
          status: "idle",
          error: "",
          modified: false,
        };

        nextFiles = [...nextFiles, entry];
        existingPathSet.add(path);
        changed = true;

        if (!activeId.value) {
          activeId.value = entry.id;
        }
      } catch (error) {
        uiError.value = formatFileError(error);
      }
    }

    if (changed) {
      files.value = nextFiles;
    }
  });

  function updateFileEntry(id, updater) {
    files.value = files.value.map((file) =>
      file.id === id ? { ...file, ...updater(file) } : file,
    );
  }

  function handleSelectFile(id) {
    activeId.value = id;
  }

  function handleRemoveFile(file) {
    batch.removeFile(file.path);
  }

  function handleClearAll() {
    commitSimplifyProgress.cancel();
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
    updateFileEntry(activeFile.value.id, (file) => ({
      content: value,
      originalSize: getByteLength(value),
      modified: value !== file.originalContent,
    }));
  }

  function handleSimplifiedChange(value) {
    if (!activeFile.value) return;
    updateFileEntry(activeFile.value.id, () => ({
      simplifiedContent: value,
      simplifiedSize: getByteLength(value),
    }));
  }

  function handleResetActive() {
    if (!activeFile.value) return;
    updateFileEntry(activeFile.value.id, (file) => ({
      content: file.originalContent,
      originalSize: getByteLength(file.originalContent),
      modified: false,
    }));
  }

  async function handleSimplifyActive() {
    if (!activeFile.value || !activeFile.value.content.trim()) return;
    if (!canSimplifyActiveFile.value || singleLoading.value || isBusy.value) {
      return;
    }

    const target = activeFile.value;
    singleLoading.value = true;
    uiError.value = "";
    updateFileEntry(target.id, () => ({ status: "simplifying" }));

    try {
      const result = await simplifyCodeCommand(target.content, target.extension);
      if (!result?.success) throw new Error("Simplification failed.");

      updateFileEntry(target.id, () => ({
        simplifiedContent: result.simplifiedCode,
        simplifiedSize: getByteLength(result.simplifiedCode),
        status: "simplified",
        error: "",
      }));
    } catch (error) {
      const msg = formatFileError(error);
      updateFileEntry(target.id, () => ({
        status: "error",
        error: msg,
      }));
      uiError.value = msg;
    } finally {
      singleLoading.value = false;
    }
  }

  function handleApplyActive() {
    if (!activeFile.value || !activeFile.value.simplifiedContent) return;
    updateFileEntry(activeFile.value.id, (file) => ({
      content: file.simplifiedContent,
      modified: file.simplifiedContent !== file.originalContent,
      status: "applied",
    }));
  }

  async function handleSimplifyAll() {
    if (!files.value.length || isBusy.value) return;

    simplifyingAll.value = true;
    cancelRequested.value = false;
    uiError.value = "";

    const localProgress = {
      completed: 0,
      total: files.value.length,
      succeeded: 0,
      failed: 0,
      cancelled: 0,
      sourcePath: "",
    };
    Object.assign(simplifyProgress, localProgress);

    for (const file of files.value) {
      if (cancelRequested.value) {
        localProgress.cancelled += 1;
        localProgress.completed += 1;
        commitSimplifyProgress({ ...localProgress });
        continue;
      }

      localProgress.sourcePath = file.path;
      file.status = "simplifying";
      triggerRef(files);
      commitSimplifyProgress({ ...localProgress });

      try {
        const result = await simplifyCodeCommand(file.content, file.extension);
        if (!result?.success) throw new Error("Simplification failed.");

        file.simplifiedContent = result.simplifiedCode;
        file.simplifiedSize = getByteLength(result.simplifiedCode);
        file.status = "simplified";
        file.error = "";
        localProgress.succeeded += 1;
      } catch (error) {
        file.status = "error";
        file.error = formatFileError(error);
        localProgress.failed += 1;
      }

      localProgress.completed += 1;
      triggerRef(files);
      commitSimplifyProgress({ ...localProgress });
    }

    commitSimplifyProgress.flush();
    simplifyProgress.sourcePath = "";
    simplifyingAll.value = false;
  }

  function handleApplyAll() {
    if (!files.value.length || isBusy.value) return;

    files.value = files.value.map((file) => {
      if (!file.simplifiedContent) return file;
      return {
        ...file,
        content: file.simplifiedContent,
        modified: file.simplifiedContent !== file.originalContent,
        status: "applied",
      };
    });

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

  onBeforeUnmount(() => {
    commitSimplifyProgress.cancel();
  });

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
