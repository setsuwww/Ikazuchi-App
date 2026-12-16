import { open, save } from "@tauri-apps/plugin-dialog";
import { isTauri } from "@tauri-apps/api/core";

export const SUPPORTED_EXTENSIONS = [
  "html",
  "htm",
  "css",
  "js",
  "ts",
  "mjs",
  "cjs",
  "json",
  "jsx",
  "tsx",
  "txt",
  "vue",
  "astro",
  "svelte",
];

const TEXT_FILE_FILTER = [
  {
    name: "Supported Files",
    extensions: SUPPORTED_EXTENSIONS,
  },
];

export async function pickFile(options = {}) {
  if (!isTauri()) return null;

  const result = await open({
    multiple: false,
    directory: false,
    title: "Select a file",
    ...options,
    filters: TEXT_FILE_FILTER,
  });

  return typeof result === "string" ? result : null;
}

export async function pickFiles(options = {}) {
  if (!isTauri()) return null;

  const result = await open({
    multiple: true,
    directory: false,
    title: "Select files",
    ...options,
    filters: TEXT_FILE_FILTER,
  });

  if (Array.isArray(result)) return result;
  return typeof result === "string" ? [result] : null;
}

export async function pickFolder(options = {}) {
  if (!isTauri()) return null;

  const result = await open({
    directory: true,
    multiple: false,
    title: "Select a folder",
    ...options,
  });

  return typeof result === "string" ? result : null;
}

export async function pickSaveLocation(options = {}) {
  if (!isTauri()) return null;

  const result = await save({
    title: "Save optimized file",
    ...options,
  });

  return typeof result === "string" ? result : null;
}
