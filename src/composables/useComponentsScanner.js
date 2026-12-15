
import { ref, computed } from "vue";
import { scanLocalFolder } from "../lib/tauri/commands";
import { readLocalTextFile } from "../lib/tauri/filesystem";

export const COMPONENT_SCAN_EXTENSIONS = [
  "html",
  "htm",
  "css",
  "js",
  "mjs",
  "cjs",
  "ts",
];

const MAX_FILE_SIZE_MB = 50;

function getExtension(path) {
  return path.split(/[\\/]/).pop()?.split(".").pop()?.toLowerCase() ?? "";
}

function getFileName(path) {
  return path.split(/[\\/]/).pop() ?? path;
}

function countLines(content) {
  if (!content.length) return 0;
  return content.split(/\r\n|\n|\r/).length;
}

export function useComponentsScanner() {
  const files = ref([]);
  const threshold = ref(500);
  const scanning = ref(false);
  const progress = ref(0);
  const errorMessage = ref("");
  const sourceLabel = ref("");

  const results = computed(() =>
    files.value.map((file) => ({
      ...file,
      status: file.error
        ? "failed"
        : file.lineCount > threshold.value
          ? "warning"
          : "safe",
    }))
  );

  const totalFiles = computed(() => files.value.length);

  const warningFiles = computed(
    () => results.value.filter((file) => file.status === "warning")
  );

  const safeFiles = computed(
    () => results.value.filter((file) => file.status === "safe")
  );

  const failedFiles = computed(
    () => results.value.filter((file) => file.status === "failed")
  );

  const totalLines = computed(() =>
    files.value.reduce((total, file) => total + (file.lineCount ?? 0), 0)
  );

  function normalizePaths(paths) {
    return [...new Set(paths)].filter((path) =>
      COMPONENT_SCAN_EXTENSIONS.includes(getExtension(path))
    );
  }

  async function scanPaths(paths, label = "Selected files") {
    const validPaths = normalizePaths(paths);

    if (!validPaths.length) {
      errorMessage.value = "No supported files were found.";
      return;
    }

    scanning.value = true;
    progress.value = 0;
    errorMessage.value = "";
    sourceLabel.value = label;
    files.value = [];

    try {
      const scannedFiles = [];

      // Sequential reading keeps memory usage predictable.
      for (let index = 0; index < validPaths.length; index++) {
        const path = validPaths[index];

        try {
          const result = await readLocalTextFile(path, MAX_FILE_SIZE_MB);
          const content = result.content ?? "";

          scannedFiles.push({
            id: path,
            path,
            name: getFileName(path),
            extension: getExtension(path),
            lineCount: countLines(content),
            size: result.size ?? new TextEncoder().encode(content).length,
            error: null,
          });
        } catch (error) {
          scannedFiles.push({
            id: path,
            path,
            name: getFileName(path),
            extension: getExtension(path),
            lineCount: 0,
            size: 0,
            error: error?.message ?? "Unable to read file.",
          });
        }

        progress.value = Math.round(
          ((index + 1) / validPaths.length) * 100
        );
      }

      files.value = scannedFiles;
    } catch (error) {
      errorMessage.value = error?.message ?? "Failed to scan files.";
    } finally {
      scanning.value = false;
    }
  }

  async function scanFolder(folderPath) {
    scanning.value = true;
    errorMessage.value = "";

    try {
      const paths = await scanLocalFolder(folderPath);

      if (!Array.isArray(paths)) {
        throw new Error("Folder scanner returned an invalid result.");
      }

      await scanPaths(paths, folderPath);
    } catch (error) {
      errorMessage.value = error?.message ?? "Failed to scan folder.";
    } finally {
      scanning.value = false;
    }
  }

  function removeFile(path) {
    files.value = files.value.filter((file) => file.path !== path);
  }

  function clearFiles() {
    files.value = [];
    progress.value = 0;
    errorMessage.value = "";
    sourceLabel.value = "";
  }

  return {
    files,
    results,
    threshold,
    scanning,
    progress,
    errorMessage,
    sourceLabel,
    totalFiles,
    warningFiles,
    safeFiles,
    failedFiles,
    totalLines,
    scanPaths,
    scanFolder,
    removeFile,
    clearFiles,
  };
}
