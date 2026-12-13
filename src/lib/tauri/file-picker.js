
import { open, save } from "@tauri-apps/plugin-dialog";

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
  return await open({
    multiple: false,
    directory: false,
    title: "Select a file",
    ...options,
    filters: TEXT_FILE_FILTER,
  });
}

export async function pickFiles(options = {}) {
  return await open({
    multiple: true,
    directory: false,
    title: "Select files",
    ...options,
    filters: TEXT_FILE_FILTER,
  });
}

export async function pickFolder(options = {}) {
  return await open({
    directory: true,
    multiple: false,
    title: "Select a folder",
    ...options,
  });
}

export async function pickSaveLocation(options = {}) {
  return await save({
    title: "Save optimized file",
    ...options,
  });
}
