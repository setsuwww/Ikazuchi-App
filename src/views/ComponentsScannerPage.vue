<script setup>
import { onMounted, onBeforeUnmount } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { FileSearch, CircleAlert } from "lucide-vue-next";

import { pickFiles, pickFolder } from "../lib/tauri/file-picker";
import { getFileMetadata } from "../lib/tauri/filesystem";

import { useComponentsScanner } from "../composables/useComponentsScanner";

import PageHeader from "../components/shared/PageHeader.vue";
import ScannerToolbar from "../components/components-scanner/ScannerToolbar.vue";
import ScannerSummary from "../components/components-scanner/ScannerSummary.vue";
import ScannerFileList from "../components/components-scanner/ScannerFileList.vue";
import ScannerThresholdPanel from "../components/components-scanner/ScannerThresholdPanel.vue";
import ScannerTipCard from "../components/components-scanner/ScannerTipCard.vue";

const scanner = useComponentsScanner();

let unlistenDragDrop;

async function browseFiles() {
  const selected = await pickFiles();

  if (selected?.length) {
    await scanner.scanPaths(selected);
  }
}

async function browseFolder() {
  const folder = await pickFolder();

  if (folder) {
    await scanner.scanFolder(folder);
  }
}

async function handleDroppedPaths(paths) {
  if (!paths?.length || scanner.scanning.value) return;

  const files = [];
  const folders = [];

  for (const path of paths) {
    try {
      const metadata = await getFileMetadata(path);

      if (metadata.isDirectory) {
        folders.push(path);
      } else if (metadata.isFile) {
        files.push(path);
      }
    } catch (error) {
      console.error("Unable to inspect dropped path:", path, error);
    }
  }

  if (folders.length === 1 && files.length === 0) {
    await scanner.scanFolder(folders[0]);
    return;
  }

  let combinedPaths = [...files];

  for (const folder of folders) {
    const { scanLocalFolder } = await import("../lib/tauri/commands");
    const folderPaths = await scanLocalFolder(folder);

    if (Array.isArray(folderPaths)) {
      combinedPaths.push(...folderPaths);
    }
  }

  if (combinedPaths.length) {
    await scanner.scanPaths(combinedPaths, "Dropped files and folders");
  }
}

onMounted(async () => {
  if (!isTauri()) return;

  try {
    const webview = getCurrentWebviewWindow();

    unlistenDragDrop = await webview.onDragDropEvent(async (event) => {
      if (event.payload.type === "drop") {
        await handleDroppedPaths(event.payload.paths);
      }
    });
  } catch (error) {
    console.error("Failed to initialize drag and drop:", error);
  }
});

onBeforeUnmount(() => {
  unlistenDragDrop?.();
});
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="FileSearch"
      title="Components Scanner"
      subtitle="Analyze your source files and identify files that may benefit from component separation."
      badge="Local analysis"
    />

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
      <!-- Main Column -->
      <div class="min-w-0 space-y-5">
        <ScannerToolbar
          :total-files="scanner.totalFiles.value"
          :scanning="scanner.scanning.value"
          :has-files="scanner.totalFiles.value > 0"
          @browse-files="browseFiles"
          @browse-folder="browseFolder"
          @clear="scanner.clearFiles"
        />

        <!-- Scanning Progress -->
        <section
          v-if="scanner.scanning.value"
          class="rounded-lg border border-zinc-200 bg-white p-5 shadow-xs"
        >
          <div class="flex items-center justify-between gap-3">
            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Analysis progress
              </h2>
              <p class="mt-0.5 text-xs text-zinc-500">
                Checking files against the
                {{ scanner.threshold.value.toLocaleString("en-US") }} line
                threshold
              </p>
            </div>

            <span
              class="inline-flex items-center rounded-full border border-violet-200 bg-violet-50 px-2.5 py-1 font-mono text-xs font-semibold tabular-nums text-violet-700"
            >
              {{ scanner.progress.value }}%
            </span>
          </div>

          <div class="mt-4 h-1.5 overflow-hidden rounded-full bg-zinc-100">
            <div
              class="h-full rounded-full bg-violet-600 transition-all duration-200"
              :style="{ width: `${scanner.progress.value}%` }"
            />
          </div>
        </section>

        <!-- Error Notice -->
        <div
          v-if="scanner.errorMessage.value"
          class="flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 p-4"
        >
          <CircleAlert :size="17" class="mt-0.5 shrink-0 text-red-600" />
          <div class="min-w-0">
            <p class="text-xs font-semibold text-red-800">Analysis failed</p>
            <p class="mt-1 text-xs text-red-700">
              {{ scanner.errorMessage.value }}
            </p>
          </div>
        </div>

        <!-- Summary & File List -->
        <template v-if="scanner.totalFiles.value">
          <ScannerSummary
            :total="scanner.totalFiles.value"
            :warnings="scanner.warningFiles.value.length"
            :safe="scanner.safeFiles.value.length"
            :failed="scanner.failedFiles.value.length"
            :lines="scanner.totalLines.value"
            :threshold="scanner.threshold.value"
          />

          <ScannerFileList
            :files="scanner.results.value"
            :threshold="scanner.threshold.value"
            @remove="scanner.removeFile"
          />
        </template>
      </div>

      <!-- Right Sidebar (Threshold & Tips) -->
      <aside class="space-y-4">
        <ScannerThresholdPanel
          :threshold="scanner.threshold.value"
          :disabled="scanner.scanning.value"
          @update:threshold="scanner.threshold.value = $event"
        />

        <ScannerTipCard />
      </aside>
    </div>
  </section>
</template>
