
<script setup>
import { ref, computed } from "vue";
import { FileCode2, FolderOpen, Zap, LoaderCircle, AlertCircle, CheckCircle2, FileDown, RotateCcw } from "lucide-vue-next";

import { pickFile } from "../lib/tauri/file-picker.js";
import { optimizeLocalFile } from "../lib/tauri/commands.js";
import { getSettings } from "../lib/tauri/store.js";
import { formatFileSize, formatFileError } from "../lib/tauri/filesystem.js";

const selectedFile = ref("");
const optimizing = ref(false);
const errorMessage = ref("");
const result = ref(null);
const successMessage = ref("");

const fileName = computed(() => {
  if (!selectedFile.value) return "";

  return selectedFile.value.split(/[\\/]/).pop();
});

const canOptimize = computed(() => {
  return selectedFile.value && !optimizing.value;
});

async function handlePickFile() {
  try {
    const path = await pickFile();

    if (!path) return;

    selectedFile.value = path;
    result.value = null;
    errorMessage.value = "";
    successMessage.value = "";
  } catch (error) {
    errorMessage.value = formatFileError(error);
  }
}

async function handleOptimize() {
  if (!selectedFile.value || optimizing.value) return;

  optimizing.value = true;
  errorMessage.value = "";
  successMessage.value = "";
  result.value = null;

  try {
    const settings = await getSettings();
    const maxSizeMb = settings.processing.maxFileSize;

    result.value = await optimizeLocalFile(
      selectedFile.value,
      maxSizeMb,
    );

    successMessage.value = "Optimization completed successfully.";
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    optimizing.value = false;
  }
}

function resetOptimizer() {
  selectedFile.value = "";
  result.value = null;
  errorMessage.value = "";
  successMessage.value = "";
}
</script>

<template>
  <section class="mx-auto space-y-6 p-8">
    <div class="mb-8">
      <h1 class="text-2xl font-semibold tracking-tight">
        Optimizer
      </h1>

      <p class="mt-1 text-sm text-zinc-500">
        Optimize your code files locally with the Rust engine.
      </p>
    </div>

    <div class="rounded-xs border border-zinc-200 bg-white">
      <div class="border-b border-zinc-200 px-5 py-4">
        <h2 class="text-sm font-semibold text-zinc-900">
          Select source file
        </h2>
        <p class="mt-1 text-xs text-zinc-500">
          Choose a supported file from your device.
        </p>
      </div>

      <div class="p-5">
        <div
          class="flex flex-col items-center justify-center rounded-md border border-dashed border-zinc-300 px-6 py-10 text-center"
        >
          <div class="mb-3 flex size-11 items-center justify-center rounded-md bg-violet-50 text-violet-600">
            <FileCode2 :size="21" />
          </div>

          <template v-if="selectedFile">
            <p class="text-sm font-medium text-zinc-900">
              {{ fileName }}
            </p>
            <p class="mt-1 max-w-full break-all text-xs text-zinc-500">
              {{ selectedFile }}
            </p>
          </template>

          <template v-else>
            <p class="text-sm font-medium text-zinc-900">
              No file selected
            </p>
            <p class="mt-1 text-xs text-zinc-500">
              Select a file to begin optimization.
            </p>
          </template>

          <button
            type="button"
            @click="handlePickFile"
            :disabled="optimizing"
            class="mt-5 inline-flex items-center gap-2 rounded-md border border-zinc-200 bg-white px-3 py-2 text-xs font-medium text-zinc-700 transition hover:bg-zinc-50 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <FolderOpen :size="15" />
            Browse files
          </button>
        </div>

        <div class="mt-5 flex items-center justify-end gap-2">
          <button
            v-if="selectedFile"
            type="button"
            @click="resetOptimizer"
            :disabled="optimizing"
            class="inline-flex items-center gap-2 rounded-md px-3 py-2 text-xs font-medium text-zinc-500 transition hover:bg-zinc-100 hover:text-zinc-900 disabled:opacity-50"
          >
            <RotateCcw :size="14" />
            Reset
          </button>

          <button
            type="button"
            @click="handleOptimize"
            :disabled="!canOptimize"
            class="inline-flex items-center gap-2 rounded-md bg-violet-600 px-4 py-2 text-xs font-medium text-white transition hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-50"
          >
            <LoaderCircle
              v-if="optimizing"
              :size="15"
              class="animate-spin"
            />
            <Zap v-else :size="15" />

            {{ optimizing ? "Optimizing..." : "Optimize file" }}
          </button>
        </div>
      </div>
    </div>

    <div
      v-if="errorMessage"
      class="flex items-start gap-3 rounded-md border border-red-200 bg-red-50 p-4"
    >
      <AlertCircle :size="17" class="mt-0.5 shrink-0 text-red-600" />
      <div>
        <p class="text-sm font-medium text-red-800">
          Optimization failed
        </p>
        <p class="mt-1 whitespace-pre-wrap text-xs text-red-700">
          {{ errorMessage }}
        </p>
      </div>
    </div>

    <div
      v-if="successMessage && result"
      class="flex items-start gap-3 rounded-md border border-emerald-200 bg-emerald-50 p-4"
    >
      <CheckCircle2 :size="17" class="mt-0.5 shrink-0 text-emerald-600" />
      <div>
        <p class="text-sm font-medium text-emerald-800">
          {{ successMessage }}
        </p>
        <p class="mt-1 text-xs text-emerald-700">
          Your original file has not been modified.
        </p>
      </div>
    </div>

    <div v-if="result" class="space-y-4">
      <div>
        <h2 class="text-sm font-semibold text-zinc-900">
          Optimization results
        </h2>
        <p class="mt-1 text-xs text-zinc-500">
          Summary of the optimization process.
        </p>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
        <div class="rounded-lg border border-zinc-200 bg-white p-4">
          <p class="text-xs text-zinc-500">Original size</p>
          <p class="mt-2 text-xl font-semibold text-zinc-900">
            {{ formatFileSize(result.original_size) }}
          </p>
        </div>

        <div class="rounded-lg border border-zinc-200 bg-white p-4">
          <p class="text-xs text-zinc-500">Optimized size</p>
          <p class="mt-2 text-xl font-semibold text-zinc-900">
            {{ formatFileSize(result.optimized_size) }}
          </p>
        </div>

        <div class="rounded-lg border border-zinc-200 bg-white p-4">
          <p class="text-xs text-zinc-500">Space saved</p>
          <p class="mt-2 text-xl font-semibold text-violet-600">
            {{ result.saved_percentage.toFixed(2) }}%
          </p>
          <p class="mt-1 text-xs text-zinc-500">
            {{ formatFileSize(result.saved_bytes) }} saved
          </p>
        </div>
      </div>

      <div class="overflow-hidden rounded-lg border border-zinc-200 bg-white">
        <div class="flex items-center justify-between border-b border-zinc-200 px-5 py-4">
          <div>
            <h3 class="text-sm font-semibold text-zinc-900">
              Optimized output
            </h3>
            <p class="mt-1 text-xs text-zinc-500">
              Format: {{ result.format.toUpperCase() }}
            </p>
          </div>

          <FileDown :size="17" class="text-zinc-400" />
        </div>

        <pre class="max-h-[480px] overflow-auto whitespace-pre-wrap break-words bg-zinc-50 p-5 font-mono text-xs leading-6 text-zinc-700">{{ result.output }}</pre>
      </div>
    </div>
  </section>
</template>
