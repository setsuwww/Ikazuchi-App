<script setup>
import { ref, computed, onUnmounted } from "vue";
import { listen } from "@tauri-apps/api/event";

import {
  Minimize2,
  FileCode2,
  FolderOpen,
  Plus,
  X,
  LoaderCircle,
  CheckCircle2,
  AlertCircle,
  Ban,
  HardDrive,
  ArrowDown,
  RefreshCw,
} from "lucide-vue-next";

import { getSettings } from "../lib/tauri/store.js";
import { pickFiles, pickFolder } from "../lib/tauri/file-picker.js";

import {
  formatFileSize,
  formatFileError,
} from "../lib/tauri/filesystem.js";

import {
  startBatchOptimization,
  cancelBatchOptimization,
} from "../lib/tauri/optimizer.js";

const selectedFiles = ref([]);
const outputFolder = ref("");

const batchProcessing = ref(false);
const cancellingBatch = ref(false);

const batchProgress = ref(null);
const batchResult = ref(null);
const batchError = ref("");

const activeBatchId = ref(null);

let unlistenProgress = null;

const canStart = computed(() => {
  return (
    selectedFiles.value.length > 0 &&
    outputFolder.value &&
    !batchProcessing.value
  );
});

const totalSaved = computed(() => {
  if (!batchResult.value) return 0;

  return batchResult.value.results.reduce(
    (total, item) => total + (item.saved_bytes || 0),
    0
  );
});

const successfulResults = computed(() => {
  return batchResult.value?.results.filter(
    (item) => item.status === "success"
  ) || [];
});

const failedResults = computed(() => {
  return batchResult.value?.results.filter(
    (item) => item.status === "failed"
  ) || [];
});

async function handlePickFiles() {
  try {
    const paths = await pickFiles();

    if (!paths || paths.length === 0) return;

    const existing = new Set(selectedFiles.value);

    for (const path of paths) {
      if (!existing.has(path)) {
        selectedFiles.value.push(path);
        existing.add(path);
      }
    }

    batchResult.value = null;
    batchProgress.value = null;
    batchError.value = "";
  } catch (error) {
    batchError.value = formatFileError(error);
  }
}

async function handlePickFolder() {
  try {
    const folder = await pickFolder();

    if (!folder) return;

    outputFolder.value = folder;
    batchResult.value = null;
    batchError.value = "";
  } catch (error) {
    batchError.value = formatFileError(error);
  }
}

function removeFile(index) {
  selectedFiles.value.splice(index, 1);
  batchResult.value = null;
}

function clearFiles() {
  selectedFiles.value = [];
  batchResult.value = null;
  batchProgress.value = null;
  batchError.value = "";
}

async function handleMinify() {
  if (!canStart.value) return;

  const batchId = crypto.randomUUID();

  batchProcessing.value = true;
  cancellingBatch.value = false;

  activeBatchId.value = batchId;
  batchResult.value = null;
  batchError.value = "";

  batchProgress.value = {
    batchId,
    total: selectedFiles.value.length,
    completed: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
    status: "starting",
  };

  try {
    unlistenProgress = await listen(
      "batch-optimization-progress",
      (event) => {
        const progress = event.payload;

        if (progress.batchId === batchId) {
          batchProgress.value = progress;
        }
      }
    );

    const settings = await getSettings();

    const result = await startBatchOptimization(
      batchId,
      [...selectedFiles.value],
      outputFolder.value,
      settings.processing.maxFileSize
    );

    batchResult.value = result;
  } catch (error) {
    batchError.value = formatFileError(error);
  } finally {
    if (unlistenProgress) {
      unlistenProgress();
      unlistenProgress = null;
    }

    batchProcessing.value = false;
    cancellingBatch.value = false;
    activeBatchId.value = null;
  }
}

async function handleCancel() {
  if (!activeBatchId.value || !batchProcessing.value) return;

  cancellingBatch.value = true;

  try {
    await cancelBatchOptimization(activeBatchId.value);
  } catch (error) {
    batchError.value = formatFileError(error);
    cancellingBatch.value = false;
  }
}

async function handleRetryFailed() {
  if (batchProcessing.value || failedResults.value.length === 0) return;

  const failedFiles = failedResults.value.map(
    (item) => item.source_path
  );

  selectedFiles.value = failedFiles;

  await handleMinify();
}

function getFileName(path) {
  return path.split(/[\\/]/).pop() || path;
}

function getStatusLabel(status) {
  const labels = {
    success: "Completed",
    failed: "Failed",
    cancelled: "Cancelled",
  };

  return labels[status] || status;
}

function getStatusClass(status) {
  const classes = {
    success: "text-emerald-700 bg-emerald-50",
    failed: "text-red-700 bg-red-50",
    cancelled: "text-amber-700 bg-amber-50",
  };

  return classes[status] || "text-zinc-600 bg-zinc-100";
}

onUnmounted(() => {
  if (unlistenProgress) {
    unlistenProgress();
  }
});
</script>

<template>
  <div class="mx-auto max-w-6xl space-y-7 p-8">
    <!-- Header -->
    <div class="flex items-start justify-between gap-4">
      <div>
        <div class="flex items-center gap-2 text-violet-600">
          <Minimize2 :size="18" />

          <span class="text-xs font-semibold uppercase tracking-[0.12em]">
            Code Optimization
          </span>
        </div>

        <h1 class="mt-2 text-2xl font-bold tracking-tight text-zinc-900">
          Minify
        </h1>

        <p class="mt-1 text-sm text-zinc-500">
          Reduce file size by removing unnecessary whitespace and formatting.
        </p>
      </div>

      <div class="flex size-11 items-center justify-center rounded-lg border border-zinc-200 bg-white text-violet-600">
        <FileCode2 :size="21" />
      </div>
    </div>

    <!-- File Selection -->
    <section class="space-y-4">
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-sm font-semibold text-zinc-900">
            Source Files
          </h2>

          <p class="mt-1 text-xs text-zinc-500">
            Select the files you want to minify.
          </p>
        </div>

        <button
          type="button"
          @click="handlePickFiles"
          :disabled="batchProcessing"
          class="flex items-center gap-2 border border-zinc-200 bg-white px-3 py-2 text-xs font-semibold text-zinc-700 transition-colors hover:bg-zinc-50 disabled:opacity-50"
        >
          <Plus :size="15" />
          Add Files
        </button>
      </div>

      <div
        v-if="selectedFiles.length === 0"
        class="flex flex-col items-center justify-center border border-dashed border-zinc-300 bg-white px-6 py-12 text-center"
      >
        <div class="flex size-12 items-center justify-center rounded-lg bg-violet-50 text-violet-600">
          <FileCode2 :size="23" />
        </div>

        <p class="mt-4 text-sm font-semibold text-zinc-800">
          No files selected
        </p>

        <p class="mt-1 text-xs text-zinc-500">
          Add HTML, CSS, JS, JSON, Vue, Astro, or Svelte files.
        </p>

        <button
          type="button"
          @click="handlePickFiles"
          :disabled="batchProcessing"
          class="mt-5 flex items-center gap-2 bg-violet-600 px-4 py-2.5 text-xs font-semibold text-white transition-colors hover:bg-violet-700 disabled:opacity-50"
        >
          <Plus :size="15" />
          Select Files
        </button>
      </div>

      <div v-else class="overflow-hidden border border-zinc-200 bg-white">
        <div class="flex items-center justify-between border-b border-zinc-100 px-4 py-3">
          <span class="text-xs font-semibold text-zinc-700">
            {{ selectedFiles.length }} selected file(s)
          </span>

          <button
            type="button"
            @click="clearFiles"
            :disabled="batchProcessing"
            class="text-xs font-medium text-zinc-400 transition-colors hover:text-red-600 disabled:opacity-50"
          >
            Clear all
          </button>
        </div>

        <div class="divide-y divide-zinc-100">
          <div
            v-for="(file, index) in selectedFiles"
            :key="file"
            class="flex items-center gap-3 px-4 py-3"
          >
            <div class="flex size-8 shrink-0 items-center justify-center rounded-md bg-zinc-100 text-zinc-500">
              <FileCode2 :size="16" />
            </div>

            <div class="min-w-0 flex-1">
              <p class="truncate text-xs font-medium text-zinc-800">
                {{ getFileName(file) }}
              </p>

              <p class="mt-0.5 truncate text-[10px] text-zinc-400">
                {{ file }}
              </p>
            </div>

            <button
              type="button"
              @click="removeFile(index)"
              :disabled="batchProcessing"
              class="flex size-7 shrink-0 items-center justify-center rounded text-zinc-400 transition-colors hover:bg-red-50 hover:text-red-600 disabled:opacity-40"
              aria-label="Remove file"
            >
              <X :size="15" />
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Output Folder -->
    <section class="space-y-3">
      <div>
        <h2 class="text-sm font-semibold text-zinc-900">
          Output Location
        </h2>

        <p class="mt-1 text-xs text-zinc-500">
          Minified files will be saved in this folder.
        </p>
      </div>

      <div class="flex items-center gap-3 border border-zinc-200 bg-white p-3">
        <div class="flex size-9 shrink-0 items-center justify-center rounded-md bg-zinc-100 text-zinc-500">
          <FolderOpen :size="17" />
        </div>

        <div class="min-w-0 flex-1">
          <p class="truncate text-xs font-medium text-zinc-800">
            {{ outputFolder || "No output folder selected" }}
          </p>

          <p class="mt-1 text-[10px] text-zinc-400">
            Output files are created separately from the originals.
          </p>
        </div>

        <button
          type="button"
          @click="handlePickFolder"
          :disabled="batchProcessing"
          class="shrink-0 border border-zinc-200 px-3 py-2 text-xs font-semibold text-zinc-700 transition-colors hover:bg-zinc-50 disabled:opacity-50"
        >
          Browse
        </button>
      </div>
    </section>

    <!-- Error -->
    <div
      v-if="batchError"
      class="flex items-start gap-3 border border-red-200 bg-red-50 p-4"
    >
      <AlertCircle :size="17" class="mt-0.5 shrink-0 text-red-600" />

      <div class="min-w-0 flex-1">
        <p class="text-xs font-semibold text-red-800">
          Minification error
        </p>

        <p class="mt-1 break-words text-xs text-red-700">
          {{ batchError }}
        </p>
      </div>

      <button
        type="button"
        @click="batchError = ''"
        class="text-red-400 hover:text-red-700"
      >
        <X :size="15" />
      </button>
    </div>

    <!-- Actions -->
    <div class="flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 pt-5">
      <p class="text-xs text-zinc-400">
        Original files will remain untouched.
      </p>

      <div class="flex items-center gap-2">
        <button
          v-if="batchProcessing"
          type="button"
          @click="handleCancel"
          :disabled="cancellingBatch"
          class="flex items-center gap-2 border border-zinc-200 bg-white px-4 py-2.5 text-xs font-semibold text-zinc-700 hover:bg-zinc-50 disabled:opacity-50"
        >
          <Ban :size="15" />
          {{ cancellingBatch ? "Cancelling..." : "Cancel" }}
        </button>

        <button
          v-else
          type="button"
          @click="handleMinify"
          :disabled="!canStart"
          class="flex items-center gap-2 bg-violet-600 px-5 py-2.5 text-xs font-semibold text-white transition-colors hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-40"
        >
          <Minimize2 :size="15" />
          Minify Files
        </button>
      </div>
    </div>

    <!-- Progress -->
    <section
      v-if="batchProcessing && batchProgress"
      class="space-y-4 border border-zinc-200 bg-white p-5"
    >
      <div class="flex items-center justify-between gap-3">
        <div class="flex items-center gap-2">
          <LoaderCircle
            :size="17"
            class="animate-spin text-violet-600"
          />

          <h2 class="text-sm font-semibold text-zinc-900">
            Minifying files...
          </h2>
        </div>

        <span class="text-xs font-semibold text-zinc-500">
          {{ batchProgress.completed }} / {{ batchProgress.total }}
        </span>
      </div>

      <div class="h-2 overflow-hidden bg-zinc-100">
        <div
          class="h-full bg-violet-600 transition-all duration-300"
          :style="{
            width: `${batchProgress.total ? (batchProgress.completed / batchProgress.total) * 100 : 0}%`,
          }"
        />
      </div>

      <div class="grid grid-cols-3 gap-3">
        <div>
          <p class="text-lg font-bold text-emerald-600">
            {{ batchProgress.succeeded }}
          </p>
          <p class="text-[10px] text-zinc-400">Completed</p>
        </div>

        <div>
          <p class="text-lg font-bold text-red-600">
            {{ batchProgress.failed }}
          </p>
          <p class="text-[10px] text-zinc-400">Failed</p>
        </div>

        <div>
          <p class="text-lg font-bold text-amber-600">
            {{ batchProgress.cancelled }}
          </p>
          <p class="text-[10px] text-zinc-400">Cancelled</p>
        </div>
      </div>

      <p
        v-if="batchProgress.sourcePath"
        class="truncate border-t border-zinc-100 pt-3 text-xs text-zinc-400"
      >
        Processing: {{ getFileName(batchProgress.sourcePath) }}
      </p>
    </section>

    <!-- Results -->
    <section
      v-if="batchResult"
      class="space-y-4"
    >
      <div class="flex items-center justify-between">
        <div>
          <h2 class="text-sm font-semibold text-zinc-900">
            Minification Results
          </h2>

          <p class="mt-1 text-xs text-zinc-500">
            Processing has finished.
          </p>
        </div>

        <button
          v-if="failedResults.length > 0"
          type="button"
          @click="handleRetryFailed"
          :disabled="batchProcessing"
          class="flex items-center gap-2 border border-zinc-200 bg-white px-3 py-2 text-xs font-semibold text-zinc-700 hover:bg-zinc-50 disabled:opacity-50"
        >
          <RefreshCw :size="14" />
          Retry Failed
        </button>
      </div>

      <!-- Summary -->
      <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <div class="border border-zinc-200 bg-white p-4">
          <p class="text-[10px] font-medium uppercase tracking-wider text-zinc-400">
            Total Files
          </p>
          <p class="mt-2 text-xl font-bold text-zinc-900">
            {{ batchResult.total_files }}
          </p>
        </div>

        <div class="border border-zinc-200 bg-white p-4">
          <p class="text-[10px] font-medium uppercase tracking-wider text-zinc-400">
            Successful
          </p>
          <p class="mt-2 text-xl font-bold text-emerald-600">
            {{ batchResult.succeeded }}
          </p>
        </div>

        <div class="border border-zinc-200 bg-white p-4">
          <p class="text-[10px] font-medium uppercase tracking-wider text-zinc-400">
            Failed
          </p>
          <p class="mt-2 text-xl font-bold text-red-600">
            {{ batchResult.failed }}
          </p>
        </div>

        <div class="border border-zinc-200 bg-white p-4">
          <p class="text-[10px] font-medium uppercase tracking-wider text-zinc-400">
            Space Saved
          </p>
          <p class="mt-2 text-xl font-bold text-violet-600">
            {{ formatFileSize(totalSaved) }}
          </p>
        </div>
      </div>

      <!-- Result List -->
      <div class="overflow-hidden border border-zinc-200 bg-white">
        <div
          v-for="(item, index) in batchResult.results"
          :key="`${item.source_path}-${index}`"
          class="flex flex-col gap-3 border-b border-zinc-100 p-4 last:border-b-0 sm:flex-row sm:items-center"
        >
          <div class="flex size-9 shrink-0 items-center justify-center rounded-md bg-zinc-100 text-zinc-500">
            <FileCode2 :size="17" />
          </div>

          <div class="min-w-0 flex-1">
            <p class="truncate text-xs font-semibold text-zinc-800">
              {{ getFileName(item.source_path) }}
            </p>

            <p class="mt-1 truncate text-[10px] text-zinc-400">
              {{ item.output_path || item.error || "No output generated" }}
            </p>

            <div
              v-if="item.status === 'success'"
              class="mt-2 flex flex-wrap items-center gap-2 text-[10px] text-zinc-500"
            >
              <span>{{ formatFileSize(item.original_size) }}</span>
              <ArrowDown :size="11" />
              <span>{{ formatFileSize(item.optimized_size) }}</span>
              <span class="font-semibold text-emerald-600">
                -{{ Number(item.saved_percentage).toFixed(2) }}%
              </span>
            </div>
          </div>

          <span
            :class="[
              'flex w-fit shrink-0 items-center gap-1.5 px-2.5 py-1.5 text-[10px] font-semibold',
              getStatusClass(item.status),
            ]"
          >
            <CheckCircle2
              v-if="item.status === 'success'"
              :size="12"
            />

            <AlertCircle
              v-else-if="item.status === 'failed'"
              :size="12"
            />

            <Ban
              v-else
              :size="12"
            />

            {{ getStatusLabel(item.status) }}
          </span>
        </div>
      </div>
    </section>

    <!-- Empty Result Hint -->
    <div
      v-if="!batchProcessing && !batchResult && selectedFiles.length > 0"
      class="flex items-center gap-3 border border-zinc-200 bg-white p-4"
    >
      <HardDrive :size="17" class="shrink-0 text-zinc-400" />

      <p class="text-xs text-zinc-500">
        {{ selectedFiles.length }} file(s) ready for minification.
      </p>
    </div>
  </div>
</template>
