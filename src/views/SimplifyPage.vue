<script setup>
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { ArrowRight, Check, Code2, FileCode2, RotateCcw, WandSparkles } from "lucide-vue-next";

import { getCurrentWebview } from "@tauri-apps/api/webview";

import PageHeader from "../components/shared/PageHeader.vue";
import SimplifyFileInsert from "../components/simplify/SimplifyFileInsert.vue";
import SimplifyFileTabs from "../components/simplify/SimplifyFileTabs.vue";
import SimplifyEditorPane from "../components/simplify/SimplifyEditorPane.vue";

import { pickFiles } from "../lib/tauri/file-picker.js";
import { readLocalTextFile } from "../lib/tauri/filesystem.js";
import { formatFileError } from "../lib/tauri/filesystem.js";

const files = ref([]);
const activeId = ref("");
const loading = ref(false);
const errorMessage = ref("");

const output = ref("");
const outputLanguage = ref("javascript");
const outputAvailable = ref(false);

let unlistenDrop = null;

const activeFile = computed(() =>
  files.value.find((file) => file.id === activeId.value) ?? null
);

const languageLabels = {
  js: "javascript",
  mjs: "javascript",
  cjs: "javascript",
  jsx: "jsx",
  ts: "typescript",
  tsx: "tsx",
  html: "html",
  htm: "html",
  css: "css",
  json: "json",
  vue: "vue",
  astro: "astro",
  svelte: "svelte",
};

function getFileName(path) {
  return path.split(/[\\/]/).pop() || path;
}

function getExtension(name) {
  const index = name.lastIndexOf(".");
  return index >= 0 ? name.slice(index + 1).toLowerCase() : "";
}

function getLanguage(extension) {
  return languageLabels[extension] || "javascript";
}

function normalizeContent(result) {
  if (typeof result === "string") return result;

  if (typeof result?.content === "string") return result.content;
  if (typeof result?.text === "string") return result.text;

  return "";
}

function invalidateOutput() {
  output.value = "";
  outputAvailable.value = false;
}

async function addFiles(paths) {
  if (!paths.length || loading.value) return;

  loading.value = true;
  errorMessage.value = "";

  try {
    for (const path of paths) {
      const existing = files.value.some((file) => file.path === path);

      if (existing) continue;

      const name = getFileName(path);
      const extension = getExtension(name);

      const rawContent = await readLocalTextFile(path);
      const content = normalizeContent(rawContent);

      const file = {
        id: crypto.randomUUID(),
        path,
        name,
        extension,
        language: getLanguage(extension),
        originalContent: content,
        content,
        modified: false,
      };

      files.value.push(file);

      if (!activeId.value) {
        activeId.value = file.id;
      }
    }

    invalidateOutput();
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    loading.value = false;
  }
}

async function handleInsertFiles() {
  try {
    const paths = await pickFiles();

    if (!paths?.length) return;

    await addFiles(paths);
  } catch (error) {
    errorMessage.value = formatFileError(error);
  }
}

function handleDroppedFiles(droppedFiles) {
  const paths = droppedFiles
    .map((file) => file.path)
    .filter(Boolean);

  if (paths.length) {
    addFiles(paths);
  }
}

function handleSelectFile(id) {
  activeId.value = id;
  invalidateOutput();
}

function handleRemoveFile(id) {
  const index = files.value.findIndex((file) => file.id === id);

  if (index === -1) return;

  files.value.splice(index, 1);

  if (activeId.value === id) {
    activeId.value = files.value[index]?.id
      ?? files.value[index - 1]?.id
      ?? "";
  }

  invalidateOutput();
}

function handleSourceChange(value) {
  if (!activeFile.value) return;

  activeFile.value.content = value;
  activeFile.value.modified =
    value !== activeFile.value.originalContent;

  invalidateOutput();
}

function resetCurrentFile() {
  if (!activeFile.value) return;

  activeFile.value.content = activeFile.value.originalContent;
  activeFile.value.modified = false;

  invalidateOutput();
}

function clearWorkspace() {
  files.value = [];
  activeId.value = "";
  output.value = "";
  outputAvailable.value = false;
  errorMessage.value = "";
}

function handleSimplify() {
  if (!activeFile.value || !activeFile.value.content.trim()) return;

  /*
   * AST Simplify Engine akan dihubungkan pada tahap backend.
   *
   * Jangan menggunakan regex untuk mengubah struktur program.
   * Hasil transformasi harus dikembalikan oleh Rust engine,
   * lalu ditampilkan pada editor output.
   */

  errorMessage.value =
    "Simplify engine belum terhubung. Source code tetap aman.";
}

function handleApplyResult() {
  if (!activeFile.value || !outputAvailable.value) return;

  activeFile.value.content = output.value;
  activeFile.value.modified =
    output.value !== activeFile.value.originalContent;

  invalidateOutput();
}

async function setupDropListener() {
  try {
    const webview = getCurrentWebview();

    unlistenDrop = await webview.onDragDropEvent((event) => {
      if (event.payload.type !== "drop") return;

      const paths = event.payload.paths ?? [];

      if (paths.length) {
        addFiles(paths);
      }
    });
  } catch (error) {
    console.error("Unable to register native drop listener:", error);
  }
}

onMounted(() => {
  setupDropListener();
});

onBeforeUnmount(() => {
  unlistenDrop?.();
});
</script>

<template>
  <section class="mx-auto w-full max-w-350 space-y-6 p-8">
    <PageHeader
      title="Code Simplify"
      subtitle="Analyze and simplify your source code while preserving its behavior."
      badge="AST-powered analysis"
      :icon="WandSparkles"
    />

    <!-- File insertion -->
    <SimplifyFileInsert
      :loading="loading"
      @select="handleInsertFiles"
      @drop="handleDroppedFiles"
    />

    <!-- Error -->
    <div
      v-if="errorMessage"
      class="border border-red-200 bg-red-50 px-4 py-3 text-xs text-red-700"
    >
      {{ errorMessage }}
    </div>

    <!-- Workspace -->
    <section class="overflow-hidden border border-zinc-200 bg-white">
      <div class="flex items-center justify-between border-b border-zinc-200 px-4 py-3">
        <div class="flex items-center gap-2">
          <Code2 :size="16" class="text-violet-600" />

          <h3 class="text-sm font-semibold text-zinc-800">
            Simplify workspace
          </h3>

          <span class="text-xs text-zinc-400">
            {{ files.length }} file(s)
          </span>
        </div>

        <button
          v-if="files.length"
          type="button"
          class="text-xs text-zinc-400 transition-colors hover:text-red-600"
          @click="clearWorkspace"
        >
          Clear workspace
        </button>
      </div>

      <!-- File tabs -->
      <SimplifyFileTabs
        :files="files"
        :active-id="activeId"
        @select="handleSelectFile"
        @remove="handleRemoveFile"
      />

      <!-- Empty state -->
      <div
        v-if="!activeFile"
        class="flex min-h-[420px] flex-col items-center justify-center px-6 text-center"
      >
        <div class="flex size-12 items-center justify-center rounded-lg bg-violet-50 text-violet-600">
          <FileCode2 :size="22" />
        </div>

        <p class="mt-4 text-sm font-semibold text-zinc-800">
          No source file selected
        </p>

        <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-500">
          Insert one or more source files to start analyzing and simplifying your code.
        </p>
      </div>

      <!-- Editor workspace -->
      <template v-else>
        <div class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-200 px-4 py-3">
          <div class="min-w-0">
            <p class="truncate text-xs font-semibold text-zinc-800">
              {{ activeFile.name }}
            </p>

            <p class="mt-1 text-[11px] text-zinc-400">
              {{ activeFile.language }} ·
              {{ activeFile.modified ? "Modified" : "Original source" }}
            </p>
          </div>

          <div class="flex items-center gap-2">
            <button
              type="button"
              :disabled="!activeFile.modified"
              class="inline-flex items-center gap-1.5 border border-zinc-200 px-3 py-2 text-xs font-medium text-zinc-600 transition-colors hover:bg-zinc-50 disabled:cursor-not-allowed disabled:opacity-40"
              @click="resetCurrentFile"
            >
              <RotateCcw :size="13" />
              Reset
            </button>

            <button
              type="button"
              :disabled="loading || !activeFile.content.trim()"
              class="inline-flex items-center gap-2 bg-violet-600 px-3.5 py-2 text-xs font-medium text-white transition-colors hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-50"
              @click="handleSimplify"
            >
              <WandSparkles :size="14" />
              Simplify
            </button>
          </div>
        </div>

        <!-- Source editor -->
        <div class="grid min-w-0 grid-cols-1 gap-px bg-zinc-200 xl:grid-cols-2">
          <SimplifyEditorPane
            title="Original source"
            :model-value="activeFile.content"
            :language="activeFile.language"
            :readonly="false"
            placeholder="Your source code..."
            @update:model-value="handleSourceChange"
          />

          <SimplifyEditorPane
            title="Simplified output"
            :model-value="output"
            :language="activeFile.language"
            :readonly="true"
            placeholder="Simplified code will appear here..."
          />
        </div>

        <!-- Output actions -->
        <div class="flex flex-wrap items-center justify-between gap-3 border-t border-zinc-200 px-4 py-3">
          <p class="text-[11px] text-zinc-400">
            Original source is never overwritten automatically.
          </p>

          <button
            type="button"
            :disabled="!outputAvailable"
            class="inline-flex items-center gap-2 border border-violet-200 bg-violet-50 px-3 py-2 text-xs font-medium text-violet-700 transition-colors hover:bg-violet-100 disabled:cursor-not-allowed disabled:opacity-40"
            @click="handleApplyResult"
          >
            <Check :size="14" />
            Apply result
            <ArrowRight :size="13" />
          </button>
        </div>
      </template>
    </section>
  </section>
</template>
