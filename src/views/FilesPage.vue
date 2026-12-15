<script setup>
import { ref } from "vue";
import { listen } from "@tauri-apps/api/event";

import { getSettings } from "../lib/tauri/store.js";
import { pickFile, pickFiles, pickFolder, pickSaveLocation } from "../lib/tauri/file-picker.js";
import { getFileMetadata, readLocalTextFile, writeLocalTextFile, formatFileSize, formatFileError, localFileExists } from "../lib/tauri/filesystem.js";

import {
  startBatchOptimization,
  cancelBatchOptimization,
} from "../lib/tauri/optimizer.js";

const selectedFiles = ref([]);
const selectedFolder = ref("");
const outputPath = ref("");
const errorMessage = ref("");

const fileMetadata = ref(null);
const fileError = ref("");
const fileContent = ref("");
const fileLoaded = ref(false);
const reading = ref(false);
const writing = ref(false);
const writeStatus = ref("");

const outputFolder = ref("");
const batchProcessing = ref(false);
const batchResult = ref(null);
const batchError = ref("");

const batchProgress = ref(null);
const activeBatchId = ref(null);
const cancellingBatch = ref(false);

async function handlePickFile() {
  errorMessage.value = "";

  try {
    const path = await pickFile();

    if (path) {
      selectedFiles.value = [path];
      fileLoaded.value = false;
      fileContent.value = "";
      fileMetadata.value = null;
      writeStatus.value = "";
      batchResult.value = null;
      batchError.value = "";
    }
  } catch (error) {
    errorMessage.value = String(error);
  }
}

async function handlePickFiles() {
  errorMessage.value = "";

  try {
    const paths = await pickFiles();

    if (paths) {
      selectedFiles.value = paths;
      fileLoaded.value = false;
      fileContent.value = "";
      fileMetadata.value = null;
      writeStatus.value = "";
      batchResult.value = null;
      batchError.value = "";
    }
  } catch (error) {
    errorMessage.value = String(error);
  }
}

async function handlePickFolder() {
  errorMessage.value = "";

  try {
    const path = await pickFolder();

    if (path) {
      selectedFolder.value = path;
    }
  } catch (error) {
    errorMessage.value = String(error);
  }
}

async function handlePickOutputFolder() {
  batchError.value = "";

  try {
    const path = await pickFolder();

    if (path) {
      outputFolder.value = path;
      batchResult.value = null;
    }
  } catch (error) {
    batchError.value = formatFileError(error);
  }
}

async function handlePickSaveLocation() {
  errorMessage.value = "";

  try {
    const path = await pickSaveLocation({
      defaultPath: "optimized.js",
      filters: [
        {
          name: "JavaScript",
          extensions: ["js"],
        },
      ],
    });

    if (path) {
      outputPath.value = path;
    }
  } catch (error) {
    errorMessage.value = String(error);
  }
}

async function handleInspectFile() {
  const path = selectedFiles.value[0];

  if (!path) return;

  fileError.value = "";
  fileMetadata.value = null;

  try {
    const metadata = await getFileMetadata(path);

    fileMetadata.value = {
      ...metadata,
      formattedSize: formatFileSize(metadata.size),
    };
  } catch (error) {
    fileError.value = String(error);
  }
}

async function handleReadFile() {
  const path = selectedFiles.value[0];

  if (!path) return;

  reading.value = true;
  fileError.value = "";
  fileContent.value = "";
  fileLoaded.value = false;

  try {
    const result = await readLocalTextFile(path, 50);

    fileContent.value = result.content;
    fileLoaded.value = true;
  } catch (error) {
    fileError.value = formatFileError(error);
  } finally {
    reading.value = false;
  }
}

async function handleWriteFile() {
  const sourcePath = selectedFiles.value[0];
  const targetPath = outputPath.value;

  if (!sourcePath || !targetPath) {
    fileError.value = "Source file and output path are required.";
    return;
  }

  const normalizePath = (path) =>
    path.replace(/\\/g, "/").replace(/\/+$/, "");

  writing.value = true;
  fileError.value = "";
  writeStatus.value = "";

  try {
    const settings = await getSettings();

    const normalizedSource = normalizePath(sourcePath);
    const normalizedTarget = normalizePath(targetPath);

    // 1. Protect original file
    if (
      settings.processing.preserveOriginal &&
      normalizedSource === normalizedTarget
    ) {
      throw new Error(
        "Output path cannot be the same as the original file while Preserve Original is enabled."
      );
    }

    // 2. Check whether output already exists
    const targetExists = await localFileExists(targetPath);

    let backupPath = null;

    if (targetExists) {
      const confirmed = window.confirm(
        "The output file already exists. Do you want to overwrite it?"
      );

      if (!confirmed) return;

      // 3. Require backup when backup setting is enabled
      if (settings.processing.createBackup) {
        backupPath = await pickSaveLocation({
          title: "Choose backup location",
          defaultPath: `${targetPath}.bak`,
        });

        if (!backupPath) return;

        const normalizedBackup = normalizePath(backupPath);

        if (
          normalizedBackup === normalizedTarget ||
          normalizedBackup === normalizedSource
        ) {
          throw new Error(
            "Backup path cannot be the same as the source or output file."
          );
        }
      }
    }

    // 4. Write output (backup is created first when required)
    const result = await writeLocalTextFile(targetPath, fileContent.value, {backupPath, overwrite: targetExists});

    writeStatus.value = result.backupPath ? `File saved successfully. Backup: ${result.backupPath}` : "File saved successfully.";
  } catch (error) {
    fileError.value = error.message || String(error);
  } finally {
    writing.value = false;
  }
}

async function handleOptimizeAll() {
  if (!selectedFiles.value.length) {
    batchError.value = "Please select at least one file.";
    return;
  }

  if (!outputFolder.value) {
    batchError.value = "Please select an output folder.";
    return;
  }

  const batchId = crypto.randomUUID();

  batchProcessing.value = true;
  cancellingBatch.value = false;
  activeBatchId.value = batchId;
  batchError.value = "";
  batchResult.value = null;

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

  let unlisten = null;

  try {
    unlisten = await listen(
      "batch-optimization-progress",
      (event) => {
        const progress = event.payload;

        if (progress.batchId !== batchId) {
          return;
        }

        batchProgress.value = progress;
      }
    );

    const settings = await getSettings();

    const result = await startBatchOptimization(
      batchId,
      selectedFiles.value,
      outputFolder.value,
      settings.processing.maxFileSize
    );

    batchResult.value = result;
  } catch (error) {
    batchError.value = formatFileError(error);
  } finally {
    if (unlisten) {
      unlisten();
    }

    batchProcessing.value = false;
    cancellingBatch.value = false;
    activeBatchId.value = null;
  }
}

async function handleCancelBatch() {
  if (!activeBatchId.value || cancellingBatch.value) {
    return;
  }

  cancellingBatch.value = true;

  try {
    await cancelBatchOptimization(activeBatchId.value);
  } catch (error) {
    batchError.value = formatFileError(error);
    cancellingBatch.value = false;
  }
}

async function handleRetryFailed() {
  if (batchProcessing.value || !batchResult.value) {
    return;
  }

  const failedFiles = batchResult.value.results
    .filter((item) => item.status === "failed")
    .map((item) => item.source_path);

  if (!failedFiles.length) {
    return;
  }

  const batchId = crypto.randomUUID();

  batchProcessing.value = true;
  cancellingBatch.value = false;
  activeBatchId.value = batchId;
  batchError.value = "";

  batchProgress.value = {
    batchId,
    total: failedFiles.length,
    completed: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
    status: "starting",
  };

  let unlisten = null;

  try {
    unlisten = await listen(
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
      failedFiles,
      outputFolder.value,
      settings.processing.maxFileSize
    );

    batchResult.value = result;
  } catch (error) {
    batchError.value = formatFileError(error);
  } finally {
    if (unlisten) {
      unlisten();
    }

    batchProcessing.value = false;
    cancellingBatch.value = false;
    activeBatchId.value = null;
  }
}
</script>

<template>
  <div class="mx-auto p-8">
    <!-- Page Header -->
    <div class="mb-8">
      <h1 class="text-2xl font-semibold tracking-tight">
        File Manager
      </h1>

      <p class="mt-1 text-sm text-zinc-500">
        Manage, inspect, read, write, and optimize local files.
      </p>
    </div>

    <div class="space-y-6 rounded-xs border border-zinc-200 bg-white p-6">
      <!-- File Actions -->
      <div class="flex flex-wrap gap-2">
        <button
          @click="handlePickFile"
          class="border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
        >
          Select File
        </button>

        <button
          @click="handlePickFiles"
          class="border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
        >
          Select Multiple Files
        </button>

        <button
          @click="handlePickFolder"
          class="border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
        >
          Select Folder
        </button>

        <button
          @click="handlePickSaveLocation"
          class="border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
        >
          Choose Output
        </button>
      </div>

      <!-- Selected Files -->
      <div
        v-if="selectedFiles.length"
        class="border-t border-zinc-100 pt-4"
      >
        <p class="mb-2 text-sm font-medium">
          Selected files
        </p>

        <div class="space-y-1">
          <p
            v-for="file in selectedFiles"
            :key="file"
            class="break-all font-mono text-xs text-zinc-600"
          >
            {{ file }}
          </p>
        </div>
      </div>

      <!-- Selected Folder -->
      <div
        v-if="selectedFolder"
        class="border-t border-zinc-100 pt-4"
      >
        <p class="mb-2 text-sm font-medium">
          Selected folder
        </p>

        <p class="break-all font-mono text-xs text-zinc-600">
          {{ selectedFolder }}
        </p>
      </div>

      <!-- Output Location -->
      <div
        v-if="outputPath"
        class="border-t border-zinc-100 pt-4"
      >
        <p class="mb-2 text-sm font-medium">
          Output location
        </p>

        <p class="break-all font-mono text-xs text-zinc-600">
          {{ outputPath }}
        </p>
      </div>

      <!-- Batch Optimization -->
      <section class="space-y-5 border-t border-zinc-100 pt-6">
        <div>
          <h2 class="text-base font-semibold">
            Batch Optimization
          </h2>

          <p class="mt-1 text-sm text-zinc-500">
            Optimize multiple files and save them into a separate folder.
          </p>
        </div>

        <!-- Output Folder -->
        <div class="space-y-2">
          <p class="text-sm font-medium">
            Output folder
          </p>

          <div class="flex items-center gap-2">
            <div class="min-w-0 flex-1 border border-zinc-200 bg-zinc-50 px-3 py-2">
              <p class="truncate font-mono text-xs text-zinc-600">
                {{ outputFolder || "No output folder selected" }}
              </p>
            </div>

            <button
              @click="handlePickOutputFolder"
              :disabled="batchProcessing"
              class="shrink-0 border border-zinc-200 px-3 py-2 text-sm hover:bg-zinc-50 disabled:cursor-not-allowed disabled:opacity-50"
            >
              Choose Folder
            </button>
          </div>
        </div>

        <!-- Batch Controls -->
        <div class="space-y-4 border-t border-zinc-100 pt-4">
          <div class="flex items-center justify-between gap-4">
            <p class="text-sm text-zinc-500">
              {{ selectedFiles.length }} file(s) selected
            </p>

            <button
              @click="handleOptimizeAll"
              :disabled="batchProcessing || !selectedFiles.length || !outputFolder"
              class="shrink-0 bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-40"
            >
              {{ batchProcessing ? "Processing..." : "Optimize All" }}
            </button>
          </div>

          <!-- Live Progress -->
          <div
            v-if="batchProcessing && batchProgress"
            class="space-y-4 border border-zinc-200 p-4"
          >
            <div class="flex items-center justify-between gap-3">
              <div>
                <p class="text-sm font-medium text-zinc-800">
                  Optimization in progress
                </p>

                <p class="mt-1 text-xs text-zinc-500">
                  {{ batchProgress.completed }} of
                  {{ batchProgress.total }} files processed
                </p>
              </div>

              <span class="text-sm font-semibold text-violet-600">
                {{
                  batchProgress.total
                    ? Math.round(
                        (batchProgress.completed / batchProgress.total) * 100
                      )
                    : 0
                }}%
              </span>
            </div>

            <!-- Progress Bar -->
            <div class="h-2 overflow-hidden rounded-full bg-zinc-100">
              <div
                class="h-full rounded-full bg-violet-600 transition-all duration-200"
                :style="{
                  width: `${
                    batchProgress.total
                      ? (batchProgress.completed / batchProgress.total) * 100
                      : 0
                  }%`,
                }"
              />
            </div>

            <!-- Live Counters -->
            <div class="flex flex-wrap gap-x-5 gap-y-2 text-xs">
              <span class="text-emerald-600">
                Success: {{ batchProgress.succeeded }}
              </span>

              <span class="text-red-600">
                Failed: {{ batchProgress.failed }}
              </span>

              <span class="text-amber-600">
                Cancelled: {{ batchProgress.cancelled }}
              </span>
            </div>

            <!-- Current File -->
            <div
              v-if="batchProgress.sourcePath"
              class="border-t border-zinc-100 pt-3"
            >
              <p class="mb-1 text-xs text-zinc-400">
                Current file
              </p>

              <p class="truncate font-mono text-xs text-zinc-600">
                {{ batchProgress.sourcePath.split(/[\\/]/).pop() }}
              </p>
            </div>

            <!-- Cancel -->
            <div class="border-t border-zinc-100 pt-3">
              <button
                type="button"
                :disabled="cancellingBatch"
                @click="handleCancelBatch"
                class="border border-red-200 px-3 py-2 text-sm font-medium text-red-600 hover:bg-red-50 disabled:cursor-not-allowed disabled:opacity-50"
              >
                {{ cancellingBatch ? "Cancelling..." : "Cancel Batch" }}
              </button>

              <p
                v-if="cancellingBatch"
                class="mt-2 text-xs text-zinc-500"
              >
                Cancellation requested. Finishing the current operation...
              </p>
            </div>
          </div>

          <!-- Processing Message -->
          <p
            v-if="batchProcessing"
            class="text-xs text-violet-600"
          >
            Processing selected files. Please wait...
          </p>
        </div>

        <!-- Batch Error -->
        <div
          v-if="batchError"
          class="border border-red-200 bg-red-50 p-3"
        >
          <p class="text-sm text-red-600">
            {{ batchError }}
          </p>
        </div>

        <!-- Batch Results -->
        <div
          v-if="batchResult"
          class="space-y-4 border-t border-zinc-100 pt-5"
        >
          <div>
            <h3 class="text-sm font-semibold">
              Optimization Results
            </h3>

            <p class="mt-1 text-xs text-zinc-500">
              Batch processing completed.
            </p>
          </div>

          <!-- Result Statistics -->
          <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
            <div class="border border-zinc-200 p-3">
              <p class="text-xs text-zinc-500">
                Total
              </p>

              <p class="mt-1 text-xl font-semibold text-zinc-800">
                {{ batchResult.total_files }}
              </p>
            </div>

            <div class="border border-zinc-200 p-3">
              <p class="text-xs text-zinc-500">
                Succeeded
              </p>

              <p class="mt-1 text-xl font-semibold text-emerald-600">
                {{ batchResult.succeeded }}
              </p>
            </div>

            <div class="border border-zinc-200 p-3">
              <p class="text-xs text-zinc-500">
                Failed
              </p>

              <p class="mt-1 text-xl font-semibold text-red-600">
                {{ batchResult.failed }}
              </p>
            </div>

            <div class="border border-zinc-200 p-3">
              <p class="text-xs text-zinc-500">
                Cancelled
              </p>

              <p class="mt-1 text-xl font-semibold text-amber-600">
                {{ batchResult.cancelled }}
              </p>
            </div>
          </div>

          <div
            v-if="batchResult.failed > 0"
            class="flex items-center justify-between gap-3 border border-amber-200 bg-amber-50 p-3"
          >
            <div>
              <p class="text-sm font-medium text-amber-800">
                {{ batchResult.failed }} file(s) failed
              </p>

              <p class="mt-1 text-xs text-amber-700">
                Retry only the files that failed.
              </p>
            </div>

            <button
              type="button"
              @click="handleRetryFailed"
              :disabled="batchProcessing"
              class="shrink-0 border border-amber-300 bg-white px-3 py-2 text-sm font-medium text-amber-800 hover:bg-amber-100 disabled:opacity-50"
            >
              Retry Failed
            </button>
          </div>

          <!-- Individual File Results -->
          <div class="space-y-2">
            <div
              v-for="(item, index) in batchResult.results"
              :key="item.source_path + index"
              class="border border-zinc-200 p-3"
            >
              <div class="flex items-start justify-between gap-3">
                <div class="min-w-0">
                  <p class="break-all font-mono text-xs text-zinc-700">
                    {{ item.source_path }}
                  </p>

                  <p
                    v-if="item.output_path"
                    class="mt-1 break-all font-mono text-xs text-zinc-400"
                  >
                    → {{ item.output_path }}
                  </p>
                </div>

                <span
                  class="shrink-0 text-xs font-semibold uppercase"
                  :class="{
                    'text-emerald-600': item.status === 'success',
                    'text-red-600': item.status === 'failed',
                    'text-amber-600': item.status === 'cancelled',
                  }"
                >
                  {{ item.status }}
                </span>
              </div>

              <!-- Successful Optimization -->
              <div
                v-if="item.status === 'success'"
                class="mt-3 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-zinc-500"
              >
                <span>
                  {{ formatFileSize(item.original_size) }}
                </span>

                <span>→</span>

                <span>
                  {{ formatFileSize(item.optimized_size) }}
                </span>

                <span class="font-medium text-emerald-600">
                  Saved {{ item.saved_percentage.toFixed(2) }}%
                </span>
              </div>

              <!-- Error / Cancellation Message -->
              <p
                v-if="item.error"
                class="mt-2 wrap-break-word text-xs"
                :class="
                  item.status === 'cancelled'
                    ? 'text-amber-600'
                    : 'text-red-600'
                "
              >
                {{ item.error }}
              </p>
            </div>
          </div>
        </div>
      </section>

      <!-- General Error -->
      <p
        v-if="errorMessage"
        class="border-t border-zinc-100 pt-3 text-sm text-red-600"
      >
        {{ errorMessage }}
      </p>
    </div>

    <!-- File Inspection -->
    <div
      v-if="selectedFiles.length"
      class="mt-6 space-y-4 border border-zinc-200 bg-white p-6"
    >
      <div>
        <h2 class="text-base font-semibold">
          File Inspection
        </h2>

        <p class="mt-1 text-sm text-zinc-500">
          Inspect metadata and read the selected file.
        </p>
      </div>

      <div class="flex flex-wrap gap-2">
        <button
          @click="handleInspectFile"
          class="border border-zinc-200 px-3 py-2 text-sm hover:bg-zinc-50"
        >
          Inspect Metadata
        </button>

        <button
          @click="handleReadFile"
          :disabled="reading"
          class="bg-violet-600 px-3 py-2 text-sm text-white hover:bg-violet-700 disabled:opacity-50"
        >
          {{ reading ? "Reading..." : "Read File" }}
        </button>
      </div>

      <!-- Metadata -->
      <div
        v-if="fileMetadata"
        class="border-t border-zinc-100 pt-3 text-sm text-zinc-600"
      >
        <p>
          Size: {{ fileMetadata.formattedSize }}
        </p>

        <p>
          File: {{ fileMetadata.isFile ? "Yes" : "No" }}
        </p>
      </div>

      <!-- File Content -->
      <pre
        v-if="fileContent"
        class="max-h-80 overflow-auto border border-zinc-200 bg-zinc-50 p-4 font-mono text-xs"
      >{{ fileContent }}</pre>

      <!-- File Error -->
      <p
        v-if="fileError"
        class="text-sm text-red-600"
      >
        {{ fileError }}
      </p>
    </div>

    <!-- File Writing -->
    <div
      class="mt-6 space-y-3 border border-zinc-200 bg-white p-6"
    >
      <div>
        <h2 class="text-base font-semibold">
          File Writing
        </h2>

        <p class="mt-1 text-sm text-zinc-500">
          Write the loaded file content to the selected output location.
        </p>
      </div>

      <button
        @click="handleWriteFile"
        :disabled="!fileLoaded || !outputPath || writing"
        class="bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-40"
      >
        {{ writing ? "Writing..." : "Write Output File" }}
      </button>

      <p
        v-if="writeStatus"
        class="break-all text-xs text-emerald-600"
      >
        {{ writeStatus }}
      </p>
    </div>
  </div>
</template>
