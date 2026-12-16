import { computed, onBeforeUnmount, onMounted, ref, shallowRef } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

import { scanLocalFolder } from "../lib/tauri/commands";
import { pickFiles, pickFolder } from "../lib/tauri/file-picker";
import { getFileMetadata, readLocalTextFile } from "../lib/tauri/filesystem";
import {
  formatFileError,
  getFileExtension,
  getFileName,
} from "../lib/utils/format";
import { debounce, throttle } from "../lib/utils/timing";

export const COMPONENT_SCAN_EXTENSIONS = [
  "html",
  "htm",
  "css",
  "js",
  "mjs",
  "cjs",
  "ts",
];

const COMPONENT_SCAN_EXTENSION_SET = new Set(COMPONENT_SCAN_EXTENSIONS);
const MAX_FILE_SIZE_MB = 50;

function countLines(content) {
  if (!content.length) return 0;
  return content.split(/\r\n|\n|\r/).length;
}

export function useComponentsScanner() {
  // shallowRef mencegah deep proxy pada ratusan/ribuan object hasil scan
  const files = shallowRef([]);
  const threshold = ref(500);
  const scanning = ref(false);
  const progress = ref(0);
  const errorMessage = ref("");
  const sourceLabel = ref("");

  let unlistenDragDrop = null;
  let disposed = false;

  const updateProgressThrottled = throttle((value) => {
    progress.value = value;
  }, 50);

  const setThresholdDebounced = debounce((value) => {
    threshold.value = value;
  }, 120);

  const results = computed(() =>
    files.value.map((file) => ({
      ...file,
      status: file.error
        ? "failed"
        : file.lineCount > threshold.value
          ? "warning"
          : "safe",
    })),
  );

  const totalFiles = computed(() => files.value.length);

  const warningFiles = computed(() =>
    results.value.filter((file) => file.status === "warning"),
  );

  const safeFiles = computed(() =>
    results.value.filter((file) => file.status === "safe"),
  );

  const failedFiles = computed(() =>
    results.value.filter((file) => file.status === "failed"),
  );

  const totalLines = computed(() =>
    files.value.reduce((total, file) => total + file.lineCount, 0),
  );

  function normalizePaths(paths) {
    return [...new Set(paths)].filter((path) =>
      COMPONENT_SCAN_EXTENSION_SET.has(getFileExtension(path)),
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

      for (let index = 0; index < validPaths.length; index++) {
        const path = validPaths[index];

        try {
          const result = await readLocalTextFile(path, MAX_FILE_SIZE_MB);
          const content =
            typeof result === "string" ? result : (result.content ?? "");
          const size =
            typeof result === "string"
              ? new TextEncoder().encode(content).length
              : (result.size ?? new TextEncoder().encode(content).length);

          scannedFiles.push({
            id: path,
            path,
            name: getFileName(path),
            extension: getFileExtension(path),
            lineCount: countLines(content),
            size,
            error: null,
          });
        } catch (error) {
          scannedFiles.push({
            id: path,
            path,
            name: getFileName(path),
            extension: getFileExtension(path),
            lineCount: 0,
            size: 0,
            error: formatFileError(error) || "Unable to read file.",
          });
        }

        updateProgressThrottled(
          Math.round(((index + 1) / validPaths.length) * 100),
        );
      }

      updateProgressThrottled.flush();
      files.value = scannedFiles;
    } catch (error) {
      errorMessage.value = formatFileError(error) || "Failed to scan files.";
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
      errorMessage.value = formatFileError(error) || "Failed to scan folder.";
    } finally {
      scanning.value = false;
    }
  }

  async function browseFiles() {
    if (scanning.value) return;

    const selected = await pickFiles();
    if (selected?.length) {
      await scanPaths(selected);
    }
  }

  async function browseFolder() {
    if (scanning.value) return;

    const folder = await pickFolder();
    if (folder) {
      await scanFolder(folder);
    }
  }

  async function handleDroppedPaths(paths) {
    if (!paths.length || scanning.value) return;

    const droppedFiles = [];
    const droppedFolders = [];

    for (const path of paths) {
      try {
        const metadata = await getFileMetadata(path);
        if (metadata.isDirectory) {
          droppedFolders.push(path);
        } else if (metadata.isFile) {
          droppedFiles.push(path);
        }
      } catch (error) {
        console.error("Unable to inspect dropped path:", path, error);
      }
    }

    if (droppedFolders.length === 1 && droppedFiles.length === 0) {
      await scanFolder(droppedFolders[0]);
      return;
    }

    const combinedPaths = [...droppedFiles];

    for (const folder of droppedFolders) {
      const folderPaths = await scanLocalFolder(folder);
      if (Array.isArray(folderPaths)) {
        combinedPaths.push(...folderPaths);
      }
    }

    if (combinedPaths.length) {
      await scanPaths(combinedPaths, "Dropped files and folders");
    }
  }

  function removeFile(path) {
    files.value = files.value.filter((file) => file.path !== path);
  }

  function clearFiles() {
    updateProgressThrottled.cancel();
    files.value = [];
    progress.value = 0;
    errorMessage.value = "";
    sourceLabel.value = "";
  }

  function setThreshold(value, immediate = false) {
    if (immediate) {
      setThresholdDebounced.cancel();
      threshold.value = value;
      return;
    }

    setThresholdDebounced(value);
  }

  onMounted(async () => {
    if (!isTauri()) return;

    try {
      const webview = getCurrentWebviewWindow();
      const unlisten = await webview.onDragDropEvent(async (event) => {
        if (event.payload.type === "drop") {
          await handleDroppedPaths(event.payload.paths);
        }
      });

      if (disposed) {
        unlisten();
        return;
      }

      unlistenDragDrop = unlisten;
    } catch (error) {
      console.error("Failed to initialize drag and drop:", error);
    }
  });

  onBeforeUnmount(() => {
    disposed = true;
    updateProgressThrottled.cancel();
    setThresholdDebounced.cancel();
    unlistenDragDrop?.();
    unlistenDragDrop = null;
  });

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
    browseFiles,
    browseFolder,
    removeFile,
    clearFiles,
    setThreshold,
  };
}
