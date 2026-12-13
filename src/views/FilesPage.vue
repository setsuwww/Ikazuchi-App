<script setup>
import { ref } from "vue";

import { getSettings } from "../lib/tauri/store.js";
import { pickFile, pickFiles, pickFolder, pickSaveLocation } from "../lib/tauri/file-picker.js";
import { getFileMetadata, readLocalTextFile, writeLocalTextFile, formatFileSize, formatFileError, localFileExists } from "../lib/tauri/filesystem.js";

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
</script>

<template>
  <div class="mx-auto p-8">
    <div class="mb-8">
      <h1 class="text-2xl font-semibold tracking-tight">
        File Manager
      </h1>

      <p class="mt-1 text-sm text-zinc-500">
        Test native file selection.
      </p>
    </div>

    <div class="space-y-4 rounded-xs border border-zinc-200 bg-white p-6">
      <button
        @click="handlePickFile"
        class="border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
      >
        Select File
      </button>

      <button
        @click="handlePickFiles"
        class="ml-2 border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
      >
        Select Multiple Files
      </button>

      <button
        @click="handlePickFolder"
        class="ml-2 border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
      >
        Select Folder
      </button>

      <button
        @click="handlePickSaveLocation"
        class="ml-2 border border-zinc-200 px-4 py-2 text-sm hover:bg-zinc-50"
      >
        Choose Output
      </button>

      <div v-if="selectedFiles.length" class="border-t border-zinc-100 pt-4">
        <p class="mb-2 text-sm font-medium">Selected files</p>

        <p
          v-for="file in selectedFiles"
          :key="file"
          class="break-all font-mono text-xs text-zinc-600"
        >
          {{ file }}
        </p>
      </div>

      <div v-if="selectedFolder" class="border-t border-zinc-100 pt-4">
        <p class="mb-2 text-sm font-medium">Selected folder</p>
        <p class="break-all font-mono text-xs text-zinc-600">
          {{ selectedFolder }}
        </p>
      </div>

      <div v-if="outputPath" class="border-t border-zinc-100 pt-4">
        <p class="mb-2 text-sm font-medium">Output location</p>
        <p class="break-all font-mono text-xs text-zinc-600">
          {{ outputPath }}
        </p>
      </div>

      <p v-if="errorMessage" class="text-sm text-red-600">
        {{ errorMessage }}
      </p>
    </div>

    <div v-if="selectedFiles.length" class="space-y-3 border-t border-zinc-100 pt-4">
      <div class="flex gap-2">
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

      <div v-if="fileMetadata" class="text-sm text-zinc-600">
        <p>Size: {{ fileMetadata.formattedSize }}</p>
        <p>File: {{ fileMetadata.isFile ? "Yes" : "No" }}</p>
      </div>

      <pre
        v-if="fileContent"
        class="max-h-80 overflow-auto border border-zinc-200 bg-zinc-50 p-4 font-mono text-xs"
      >{{ fileContent }}</pre>

      <p v-if="fileError" class="text-sm text-red-600">
        {{ fileError }}
      </p>
    </div>

    <pre class="text-xs text-red-500">{{ {
      fileLoaded,
      outputPath,
      writing
    } }}</pre>

    <div class="border-t border-zinc-100 pt-4">
      <button
        @click="handleWriteFile"
        :disabled="!fileLoaded || !outputPath || writing"
        class="bg-violet-600 px-4 py-2 text-sm font-medium text-white hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-40"
      >
        {{ writing ? "Writing..." : "Write Output File" }}
      </button>

      <p
        v-if="writeStatus"
        class="mt-3 break-all text-xs text-emerald-600"
      >
        {{ writeStatus }}
      </p>
    </div>

  </div>
</template>
