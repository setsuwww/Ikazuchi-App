
<script setup>
import { ref, computed, onMounted, onBeforeUnmount } from "vue";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { listen } from "@tauri-apps/api/event";

import { Zap, Loader2, FileText, XCircle, Code2, Gauge, Files, FolderOpen, Trash2, X, Play, LoaderCircle, CheckCircle2, CircleAlert, Ban, FolderCheck } from "lucide-vue-next";

import PageHeader from "../components/shared/PageHeader.vue";
import EnginePanel from "../components/optimizer/EnginePanel.vue";
import ProcessingPanel from "../components/optimizer/ProcessingPanel.vue";
import TipCard from "../components/optimizer/TipCard.vue";
import NoticeAlert from "../components/optimizer/NoticeAlert.vue";
import ResultMetric from "../components/optimizer/ResultMetric.vue";
import SizeComparison from "../components/optimizer/SizeComparison.vue";
import OutputPreview from "../components/optimizer/OutputPreview.vue";

import { pickFiles, pickFolder } from "../lib/tauri/file-picker.js";
import { scanLocalFolder, startBatchOptimization, cancelBatchOptimization, optimizeLocalFile } from "../lib/tauri/commands.js";
import { getSettings } from "../lib/tauri/store.js";
import { formatFileSize, formatFileError } from "../lib/tauri/filesystem.js";

const files = ref([]);
const sourceRoot = ref("");
const outputDir = ref("");

const processing = ref(false);
const cancelling = ref(false);
const scanning = ref(false);

const errorMessage = ref("");
const successMessage = ref("");

const batchId = ref("");
const batchProgress = ref({
  total: 0,
  completed: 0,
  succeeded: 0,
  failed: 0,
  cancelled: 0,
  sourcePath: "",
  status: "idle",
  outputPath: null,
  error: null,
});

const batchResult = ref(null);
const previewResult = ref(null);

let unlistenProgress = null;
let unlistenDrop = null;

const showConfirmModal = ref(false);

const supportedExtensions = [
  "html", "htm", "css", "js", "mjs", "cjs",
  "jsx", "ts", "tsx", "json", "vue", "astro", "svelte",
];

const totalFiles = computed(() => files.value.length);

const progressPercentage = computed(() => {
  if (!batchProgress.value.total) return 0;

  return Math.round(
    (batchProgress.value.completed / batchProgress.value.total) * 100,
  );
});

const canStart = computed(() => {
  return files.value.length > 0 && !processing.value && !scanning.value;
});

const totalOriginalSize = computed(() => {
  return (batchResult.value?.results || []).reduce(
    (total, item) => total + (item.originalSize || 0),
    0,
  );
});

const totalOptimizedSize = computed(() => {
  return (batchResult.value?.results || []).reduce(
    (total, item) => total + (item.optimizedSize || 0),
    0,
  );
});

const totalSavedBytes = computed(() => {
  return Math.max(0, totalOriginalSize.value - totalOptimizedSize.value);
});

const totalSavedPercentage = computed(() => {
  if (!totalOriginalSize.value) return 0;

  return (totalSavedBytes.value / totalOriginalSize.value) * 100;
});

const successfulResults = computed(() => {
  return (batchResult.value?.results || []).filter(
    (item) => item.status === "success",
  );
});

const failedResults = computed(() => {
  return (batchResult.value?.results || []).filter(
    (item) => item.status === "failed",
  );
});

function getFileName(path) {
  return path.split(/[\\/]/).pop() || path;
}

function getExtension(path) {
  const name = getFileName(path);
  const index = name.lastIndexOf(".");

  return index > -1 ? name.slice(index + 1).toLowerCase() : "";
}

function isSupportedFile(path) {
  return supportedExtensions.includes(getExtension(path));
}

function getParentPath(path) {
  const normalized = path.replace(/[\\/]+$/, "");
  const separator = Math.max(
    normalized.lastIndexOf("/"),
    normalized.lastIndexOf("\\"),
  );

  return separator > -1 ? normalized.slice(0, separator) : "";
}

function getFolderOutputPath(folderPath) {
  const normalized = folderPath.replace(/[\\/]+$/, "");
  const separator = Math.max(
    normalized.lastIndexOf("/"),
    normalized.lastIndexOf("\\"),
  );

  const parent = separator > -1 ? normalized.slice(0, separator) : "";
  const folderName = normalized.slice(separator + 1);
  const delimiter = normalized.includes("\\") ? "\\" : "/";

  return `${parent}${delimiter}${folderName}_optimized`;
}

function getFilesOutputPath(paths) {
  const parent = getParentPath(paths[0]);

  if (!parent) return "";

  const delimiter = paths[0].includes("\\") ? "\\" : "/";

  return `${parent}${delimiter}optimized`;
}

function resetResults() {
  batchResult.value = null;
  previewResult.value = null;
  successMessage.value = "";
  errorMessage.value = "";

  batchProgress.value = {
    total: 0,
    completed: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
    status: "idle",
    outputPath: null,
    error: null,
  };
}

function addFiles(paths) {
  const existing = new Set(files.value);
  const validPaths = paths.filter(
    (path) => isSupportedFile(path) && !existing.has(path),
  );

  if (!validPaths.length) return;

  files.value = [...files.value, ...validPaths];

  if (!sourceRoot.value) {
    outputDir.value = getFilesOutputPath(files.value);
  }

  resetResults();
}

async function addFolder(folderPath) {
  if (!folderPath || scanning.value) return;

  scanning.value = true;
  errorMessage.value = "";

  try {
    const scannedPaths = await scanLocalFolder(folderPath);

    if (!Array.isArray(scannedPaths)) {
      throw new Error("Folder scanner returned an invalid result.");
    }

    const existing = new Set(files.value);
    const newPaths = scannedPaths.filter(
      (path) => isSupportedFile(path) && !existing.has(path),
    );

    if (!newPaths.length) {
      errorMessage.value = "No supported source files were found in this folder.";
      return;
    }

    files.value = [...files.value, ...newPaths];

    if (!sourceRoot.value && files.value.length === newPaths.length) {
      sourceRoot.value = folderPath;
      outputDir.value = getFolderOutputPath(folderPath);
    } else {
      sourceRoot.value = "";
      outputDir.value = getFilesOutputPath(files.value);
    }

    resetResults();
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    scanning.value = false;
  }
}

async function handleDroppedPaths(paths) {
  if (!paths?.length || processing.value || scanning.value) return;

  for (const path of paths) {
    try {
      const scannedPaths = await scanLocalFolder(path);

      if (Array.isArray(scannedPaths)) {
        const existing = new Set(files.value);
        const newPaths = scannedPaths.filter(
          (item) => isSupportedFile(item) && !existing.has(item),
        );

        if (newPaths.length) {
          files.value = [...files.value, ...newPaths];

          if (!sourceRoot.value && files.value.length === newPaths.length) {
            sourceRoot.value = path;
            outputDir.value = getFolderOutputPath(path);
          } else {
            sourceRoot.value = "";
            outputDir.value = getFilesOutputPath(files.value);
          }

          resetResults();
        }

        continue;
      }
    } catch {
      // A dropped path that is not a directory is treated as a file.
    }

    addFiles([path]);
  }
}

async function handleBrowseFiles() {
  try {
    const paths = await pickFiles();

    if (paths?.length) {
      sourceRoot.value = "";
      addFiles(paths);
      outputDir.value = getFilesOutputPath(files.value);
    }
  } catch (error) {
    errorMessage.value = formatFileError(error);
  }
}

async function handleBrowseFolder() {
  try {
    const folderPath = await pickFolder();

    if (folderPath) {
      await addFolder(folderPath);
    }
  } catch (error) {
    errorMessage.value = formatFileError(error);
  }
}

function removeFile(path) {
  if (processing.value) return;

  files.value = files.value.filter((item) => item !== path);

  if (!files.value.length) {
    sourceRoot.value = "";
    outputDir.value = "";
  } else if (!sourceRoot.value) {
    outputDir.value = getFilesOutputPath(files.value);
  }

  resetResults();
}

function clearFiles() {
  if (processing.value) return;

  files.value = [];
  sourceRoot.value = "";
  outputDir.value = "";

  resetResults();
}

async function startOptimization() {
  if (!files.value.length || processing.value || !outputDir.value) return;

  showConfirmModal.value = true;
}

function cancelConfirmation() {
  showConfirmModal.value = false;
}

async function confirmOptimization() {
  if (processing.value || !files.value.length) return;

  showConfirmModal.value = false;

  await executeOptimization();
}

async function executeOptimization() {
  processing.value = true;
  cancelling.value = false;
  errorMessage.value = "";
  successMessage.value = "";
  batchResult.value = null;
  previewResult.value = null;

  const currentBatchId = crypto.randomUUID();
  batchId.value = currentBatchId;

  try {
    const settings = await getSettings();
    const maxSizeMb = settings.processing.maxFileSize;

    if (files.value.length === 1) {
      previewResult.value = await optimizeLocalFile(
        files.value[0],
        maxSizeMb
      );
    }

    const result = await startBatchOptimization({
      batchId: currentBatchId,
      paths: files.value,
      outputDir: outputDir.value,
      sourceRoot: sourceRoot.value || null,
      outputMode: sourceRoot.value
        ? "preserve_structure"
        : "directory",
      maxSizeMb,
    });

    batchResult.value = result;
    successMessage.value = "Optimization completed successfully.";

    batchProgress.value = {
      ...batchProgress.value,
      completed: result.completed ?? files.value.length,
      succeeded: result.succeeded ?? 0,
      failed: result.failed ?? 0,
      status: "completed",
    };
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    processing.value = false;
    cancelling.value = false;
  }
}

async function cancelOptimization() {
  if (!processing.value || !batchId.value || cancelling.value) return;

  cancelling.value = true;

  try {
    await cancelBatchOptimization(batchId.value);
  } catch (error) {
    errorMessage.value = formatFileError(error);
    cancelling.value = false;
  }
}

async function setupProgressListener() {
  unlistenProgress = await listen(
    "batch-optimization-progress",
    (event) => {
      const payload = event.payload;

      if (payload?.batchId !== batchId.value) return;

      batchProgress.value = {
        ...batchProgress.value,
        total: payload.total ?? batchProgress.value.total,
        completed: payload.completed ?? 0,
        succeeded: payload.succeeded ?? 0,
        failed: payload.failed ?? 0,
        cancelled: payload.cancelled ?? 0,
        sourcePath: payload.sourcePath ?? "",
        status: payload.status ?? "processing",
        outputPath: payload.outputPath ?? null,
        error: payload.error ?? null,
      };
    },
  );
}

async function setupDropListener() {
  unlistenDrop = await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type !== "drop") return;

    handleDroppedPaths(event.payload.paths);
  });
}

onMounted(async () => {
  try {
    await Promise.all([
      setupProgressListener(),
      setupDropListener(),
    ]);
  } catch (error) {
    console.error("Failed to initialize optimizer listeners:", error);
  }
});

onBeforeUnmount(() => {
  unlistenProgress?.();
  unlistenDrop?.();
});
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="Zap"
      title="Minify & Optimizer"
      subtitle="Minify and optimize your source code locally with the Rust engine."
      badge="Local processing"
    />

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
      <div class="min-w-0 space-y-5">
        <!-- Input -->
        <section class="rounded-xs border border-zinc-200 bg-white">
          <div class="border-b border-zinc-100 px-5 py-4">
            <div class="flex items-center justify-between gap-3">
              <div>
                <h2 class="text-sm font-semibold text-zinc-900">
                  Source files
                </h2>
                <p class="mt-1 text-xs text-zinc-500">
                  Drop files or folders here, or browse your computer.
                </p>
              </div>

              <span
                class="rounded-xs border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600"
              >
                {{ totalFiles }} files
              </span>
            </div>
          </div>

          <div class="p-5">
            <div
              class="flex min-h-44 flex-col items-center justify-center rounded-xs border border-dashed border-zinc-300 bg-zinc-50/70 px-5 py-8 text-center"
            >
              <div
                class="flex h-11 w-11 items-center justify-center rounded-xs border border-zinc-200 bg-white text-zinc-600"
              >
                <Files :size="21" />
              </div>

              <p class="mt-3 text-sm font-medium text-zinc-800">
                Drag and drop files or folders
              </p>

              <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-500">
                Folders are scanned recursively. Supported source files are
                added to the processing queue.
              </p>

              <div class="mt-4 flex flex-wrap justify-center gap-2">
                <button
                  type="button"
                  :disabled="processing || scanning"
                  class="inline-flex h-9 items-center gap-2 rounded-xs bg-violet-700 px-3.5 text-xs font-medium text-white transition hover:bg-violet-900 disabled:cursor-not-allowed disabled:opacity-50"
                  @click="handleBrowseFiles"
                >
                  <Files :size="14" />
                  Browse Files
                </button>

                <button
                  type="button"
                  :disabled="processing || scanning"
                  class="inline-flex h-9 items-center gap-2 rounded-xs border border-zinc-300 bg-white px-3.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-50 disabled:cursor-not-allowed disabled:opacity-50"
                  @click="handleBrowseFolder"
                >
                  <FolderOpen :size="14" />
                  Browse Folder
                </button>
              </div>

              <div
                v-if="scanning"
                class="mt-4 flex items-center gap-2 text-xs text-zinc-500"
              >
                <LoaderCircle :size="14" class="animate-spin" />
                Scanning folder...
              </div>
            </div>
          </div>
        </section>

        <!-- Queue -->
        <section class="overflow-hidden rounded-xs border border-zinc-200 bg-white">
          <div
            class="flex items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
          >
            <div>
              <h2 class="text-sm font-semibold text-zinc-700">
                Processing queue
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                {{ totalFiles }} source files selected
              </p>
            </div>

            <button
              v-if="files.length"
              type="button"
              :disabled="processing"
              class="inline-flex items-center gap-1.5 text-xs font-medium text-zinc-500 transition hover:text-red-600 disabled:opacity-40"
              @click="clearFiles"
            >
              <Trash2 :size="13" />
              Clear all
            </button>
          </div>

          <div v-if="files.length" class="max-h-80 divide-y divide-zinc-100 overflow-y-auto">
            <div
              v-for="(file, index) in files"
              :key="file"
              class="flex items-center gap-3 px-5 py-3"
            >
              <div
                class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xs border border-amber-100 bg-amber-50 text-amber-500"
              >
                <FileText :size="16" />
              </div>

              <div class="min-w-0 flex-1">
                <p class="truncate text-xs font-medium text-zinc-700">
                  {{ getFileName(file) }}
                </p>
                <p class="mt-1 truncate text-[11px] text-zinc-400">
                  {{ file }}
                </p>
              </div>

              <span
                class="shrink-0 rounded-xs border border-zinc-200 px-2 py-1 text-[10px] font-medium uppercase text-zinc-500"
              >
                {{ getExtension(file) || "FILE" }}
              </span>

              <button
                type="button"
                :disabled="processing"
                class="flex h-7 w-7 shrink-0 items-center justify-center rounded text-zinc-400 transition hover:bg-zinc-100 hover:text-red-600 disabled:opacity-30"
                aria-label="Remove file"
                @click="removeFile(file)"
              >
                <X :size="14" />
              </button>
            </div>
          </div>

          <div v-else class="px-5 py-10 text-center">
            <Files :size="22" class="mx-auto text-zinc-300" />
            <p class="mt-3 text-xs font-medium text-zinc-600">
              No files in queue
            </p>
            <p class="mt-1 text-xs text-zinc-400">
              Select files or drop a folder to get started.
            </p>
          </div>
        </section>

        <!-- Output -->
        <section class="rounded-xs border border-zinc-200 bg-white p-5">
          <div class="flex items-start gap-3">
            <div
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xs border border-lime-200 bg-lime-50 text-lime-600"
            >
              <FolderCheck :size="17" />
            </div>

            <div class="min-w-0 flex-1">
              <h2 class="text-sm font-semibold text-zinc-900">
                Output location
              </h2>
              <p class="mt-1 text-xs leading-5 text-zinc-500">
                Original files remain unchanged. Optimized files are saved
                into a separate directory.
              </p>

              <div
                v-if="outputDir"
                class="mt-3 break-all rounded-xs border border-lime-100 bg-lime-50/50 px-3 py-2.5 font-mono text-xs text-lime-800"
              >
                {{ outputDir }}
              </div>

              <p v-else class="mt-3 text-xs text-zinc-400">
                Output location will be determined after selecting source files.
              </p>

              <p class="mt-2 text-[11px] text-zinc-400">
                {{
                  sourceRoot
                    ? "Folder mode · Preserve nested directory structure"
                    : "File mode · Save optimized files in a separate directory"
                }}
              </p>
            </div>
          </div>
        </section>

        <NoticeAlert
          v-if="errorMessage"
          type="error"
          title="Optimization failed"
          :message="errorMessage"
        />

        <NoticeAlert
          v-if="successMessage"
          type="success"
          :title="successMessage"
          message="Your original source files have not been modified."
        />

        <!-- Process controls -->
        <section class="rounded-xs border border-zinc-200 bg-white p-5">
          <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Minify & Optimize
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                Process all selected files using the local Rust engine.
              </p>
            </div>

            <div class="flex items-center gap-2">
              <button
                v-if="processing"
                type="button"
                :disabled="cancelling"
                class="inline-flex h-10 items-center justify-center gap-2 rounded-xs border border-zinc-200 px-4 text-xs font-medium text-zinc-700 transition hover:bg-zinc-50 disabled:opacity-50"
                @click="cancelOptimization"
              >
                <Ban :size="14" />
                {{ cancelling ? "Cancelling..." : "Cancel" }}
              </button>

              <button
                type="button"
                :disabled="!canStart"
                class="inline-flex h-10 items-center justify-center gap-2 rounded-xs bg-violet-700 px-4 text-xs font-semibold text-white transition hover:bg-violet-900 disabled:cursor-not-allowed disabled:opacity-40"
                @click="startOptimization"
              >
                <LoaderCircle
                  v-if="processing"
                  :size="15"
                  class="animate-spin"
                />
                <Play v-else :size="14" />
                {{ processing ? "Processing..." : "Start Optimization" }}
              </button>
            </div>
          </div>
        </section>

        <!-- Progress -->
        <section
          v-if="processing || batchProgress.completed > 0"
          class="rounded-xs border border-zinc-200 bg-white p-5 shadow-xs"
        >
          <!-- Header -->
          <div class="flex items-center justify-between gap-3">
            <div class="flex items-center gap-3">
              <div>
                <h2 class="text-sm font-semibold text-zinc-900">
                  Processing progress
                </h2>
                <p class="mt-0.5 text-xs text-zinc-500">
                  {{ batchProgress.completed }} of {{ batchProgress.total }} files completed
                </p>
              </div>
            </div>

            <span
              class="inline-flex items-center rounded-xs border border-violet-200 bg-violet-50 px-2.5 py-1 text-xs font-semibold tabular-nums text-violet-700"
            >
              {{ progressPercentage }}%
            </span>
          </div>

          <!-- Stat Cards -->
          <div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
            <!-- Succeeded -->
            <div
              class="flex items-center gap-3 border-0 border-l-4 pl-4 py-2 bg-emerald-50/70 border-emerald-200/80"
            >
              <div class="min-w-0">
                <p class="text-lg leading-tight font-semibold tabular-nums text-emerald-700">
                  {{ batchProgress.succeeded }}
                </p>
                <p class="text-[11px] font-medium text-emerald-600/90">Succeeded</p>
              </div>
            </div>

            <!-- Cancelled -->
            <div
              class="flex items-center gap-3 border-0 border-l-4 pl-4 py-2 bg-amber-50/70 border-amber-200/80"
            >
              <div class="min-w-0">
                <p class="text-lg leading-tight font-semibold tabular-nums text-amber-700">
                  {{ batchProgress.cancelled }}
                </p>
                <p class="text-[11px] font-medium text-amber-600/90">Cancelled</p>
              </div>
            </div>

            <!-- Failed -->
            <div
              class="flex items-center gap-3 border-0 border-l-4 pl-4 py-2 bg-rose-50/70 border-rose-200/80"
            >
              <div class="min-w-0">
                <p class="text-lg leading-tight font-semibold tabular-nums text-rose-700">
                  {{ batchProgress.failed }}
                </p>
                <p class="text-[11px] font-medium text-rose-600/90">Failed</p>
              </div>
            </div>
          </div>

          <!-- Current Processing File -->
          <div
            v-if="batchProgress.sourcePath"
            class="mt-4 flex items-center gap-2 border-t border-zinc-100 pt-3 text-xs text-zinc-500"
          >
            <span class="truncate">
              Processing:
              <span class="font-medium text-zinc-700">
                {{ getFileName(batchProgress.sourcePath) }}
              </span>
            </span>
          </div>
        </section>

        <!-- Results -->
        <template v-if="batchResult">
          <section class="space-y-4">
            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Optimization results
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                Summary of all processed source files.
              </p>
            </div>

            <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
              <ResultMetric
                :icon="FileText"
                label="Original size"
                :value="formatFileSize(totalOriginalSize)"
              />

              <ResultMetric
                :icon="Code2"
                label="Optimized size"
                :value="formatFileSize(totalOptimizedSize)"
              />

              <ResultMetric
                :icon="Gauge"
                label="Space saved"
                :value="`${totalSavedPercentage.toFixed(2)}%`"
                :detail="`${formatFileSize(totalSavedBytes)} saved`"
                accent
              />
            </div>

            <SizeComparison
              :original-size="totalOriginalSize"
              :optimized-size="totalOptimizedSize"
            />
          </section>

          <section class="overflow-hidden rounded-xs border border-zinc-200 bg-white">
            <div class="border-b border-zinc-100 px-5 py-4">
              <h2 class="text-sm font-semibold text-zinc-900">
                File results
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                {{ successfulResults.length }} successful ·
                {{ failedResults.length }} failed
              </p>
            </div>

            <div class="divide-y divide-zinc-100">
              <div
                v-for="item in batchResult.results || []"
                :key="item.sourcePath"
                class="flex items-center gap-3 px-5 py-3"
              >
                <CheckCircle2
                  v-if="item.status === 'success'"
                  :size="16"
                  class="mt-0.5 shrink-0 text-emerald-600"
                />

                <CircleAlert
                  v-else-if="item.status === 'failed'"
                  :size="16"
                  class="mt-0.5 shrink-0 text-red-600"
                />

                <Ban
                  v-else
                  :size="16"
                  class="mt-0.5 shrink-0 text-zinc-400"
                />

                <div class="min-w-0 flex-1">
                  <p class="truncate text-xs font-medium text-zinc-800">
                    {{ getFileName(item.sourcePath) }}
                  </p>

                  <p
                    v-if="item.outputPath"
                    class="mt-1 break-all text-[11px] text-zinc-400"
                  >
                    {{ item.outputPath }}
                  </p>

                  <p
                    v-if="item.error"
                    class="mt-1 text-[11px] text-red-500"
                  >
                    {{ item.error }}
                  </p>
                </div>

                <div
                  v-if="item.status === 'success'"
                  class="shrink-0 text-right"
                >
                  <p class="text-xs font-medium text-zinc-700">
                    {{ formatFileSize(item.optimizedSize || 0) }}
                  </p>
                  <p class="mt-1 text-[11px] text-emerald-600">
                    -{{ (item.savedPercentage || 0).toFixed(2) }}%
                  </p>
                </div>

                <span
                  v-else
                  class="shrink-0 text-[10px] font-medium uppercase text-zinc-400"
                >
                  {{ item.status }}
                </span>
              </div>
            </div>
          </section>
        </template>

        <!-- Single-file preview -->
        <section
          v-if="previewResult"
          class="space-y-4"
        >
          <div>
            <h2 class="text-sm font-semibold text-zinc-900">
              Source preview
            </h2>
            <p class="mt-1 text-xs text-zinc-500">
              Preview of the optimized content for the selected single file.
            </p>
          </div>

          <OutputPreview
            :output="previewResult.output"
            :format="previewResult.format"
          />
        </section>
      </div>

      <aside class="space-y-4">
        <EnginePanel />
        <ProcessingPanel />
        <TipCard />
      </aside>
    </div>

    <Teleport to="body">
      <Transition
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="opacity-0"
        enter-to-class="opacity-100"
        leave-active-class="transition duration-150 ease-in"
        leave-from-class="opacity-100"
        leave-to-class="opacity-0"
      >
        <div
          v-if="showConfirmModal"
          class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm p-4"
          @click.self="cancelConfirmation"
          @keydown.esc="cancelConfirmation"
        >
          <div
            class="w-full max-w-xl rounded-xs border border-neutral-300 bg-white p-6 shadow-xl"
            role="dialog"
            aria-modal="true"
            aria-labelledby="optimization-confirm-title"
          >
            <div class="mb-5 flex items-start gap-3">
              <div
                class="flex size-10 shrink-0 items-center justify-center rounded-xs bg-amber-50 text-amber-600"
              >
                <FolderOpen :size="20" />
              </div>

              <div>
                <h2
                  id="optimization-confirm-title"
                  class="text-base font-semibold text-neutral-900"
                >
                  Confirm optimization
                </h2>

                <p class="mt-1 text-sm text-neutral-500">
                  Review the operation before continuing.
                </p>
              </div>
            </div>

            <div class="space-y-4">
              <div
                class="rounded-xs border border-neutral-200 bg-neutral-50 p-3"
              >
                <p class="mb-2 text-xs font-medium uppercase tracking-wide text-neutral-500">
                  Operation details
                </p>

                <div class="space-y-3 text-sm">
                  <div class="flex items-start justify-between gap-4">
                    <span class="shrink-0 text-neutral-500">Files</span>
                    <span class="text-right font-medium text-neutral-900">
                      {{ files.length }} file(s)
                    </span>
                  </div>

                  <div class="flex items-start justify-between gap-4">
                    <span class="shrink-0 text-neutral-500">Output mode</span>
                    <span class="text-right font-medium text-neutral-900">
                      {{ sourceRoot ? "Preserve folder structure" : "Output directory" }}
                    </span>
                  </div>

                  <div class="border-t border-neutral-200 pt-3">
                    <p class="mb-1 text-xs text-neutral-500">
                      Output location
                    </p>

                    <p class="break-all font-mono text-xs text-neutral-800">
                      {{ outputDir }}
                    </p>
                  </div>
                </div>
              </div>

              <div
                class="flex gap-3 rounded-xs border border-amber-200 bg-amber-50 p-3"
              >
                <CircleAlert
                  :size="18"
                  class="mt-0.5 shrink-0 text-amber-600"
                />

                <div class="text-xs leading-relaxed text-amber-800">
                  <p class="font-semibold">Please review before proceeding.</p>

                  <ul class="mt-2 list-inside list-disc space-y-1">
                    <li>
                      Output directory will be created if it does not exist.
                    </li>
                    <li>
                      If the directory already exists, it will be used.
                    </li>
                    <li>
                      Existing source files will not be modified.
                    </li>
                  </ul>
                </div>
              </div>
            </div>

            <div class="mt-6 flex justify-end gap-2">
              <button
                type="button"
                class="rounded-xs border border-neutral-200 px-4 py-2 text-sm font-medium text-neutral-700 transition hover:bg-neutral-100"
                @click="cancelConfirmation"
              >
                Cancel
              </button>

              <button
                type="button"
                class="inline-flex items-center gap-2 rounded-xs bg-amber-600 px-4 py-2 text-sm font-medium text-white transition hover:amber-700"
                @click="confirmOptimization"
              >
                <Zap :size="15" />
                Confirm & Optimize
              </button>
            </div>
          </div>
        </div>
      </Transition>
    </Teleport>
  </section>
</template>
