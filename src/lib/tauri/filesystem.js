import { invoke } from "@tauri-apps/api/core";

import {
  stat,
  exists,
  readTextFile,
  copyFile,
} from "@tauri-apps/plugin-fs";

/**
 * Mengambil metadata file.
 */
export async function getFileMetadata(path) {
  if (!path) throw new Error("File path is required.");

  const metadata = await stat(path);

  return {
    size: metadata.size,
    isFile: metadata.isFile,
    isDirectory: metadata.isDirectory,
    modifiedAt: metadata.mtime,
    createdAt: metadata.birthtime,
  };
}

/**
 * Membaca file teks dengan batas ukuran.
 */
export async function readLocalTextFile(path, maxSizeMB = 50) {
  if (!path) {
    throw new Error("File path is required.");
  }

  return await invoke("read_local_text_file", {
    path,
    maxSizeMb: maxSizeMB,
  });
}

/**
 * Memeriksa keberadaan file.
 */
export async function localFileExists(path) {
  if (!path) throw new Error("File path is required.");

  return await exists(path);
}

/**
 * Membuat backup file sebelum overwrite.
 */
export async function createLocalBackup(sourcePath, backupPath) {
  if (!sourcePath || !backupPath) {
    throw new Error("Source and backup paths are required.");
  }

  if (sourcePath === backupPath) {
    throw new Error("Backup path cannot be the same as source path.");
  }

  if (!(await exists(sourcePath))) {
    throw new Error("Source file does not exist.");
  }

  if (await exists(backupPath)) {
    throw new Error(
      "Backup destination already exists. Choose another path."
    );
  }

  await copyFile(sourcePath, backupPath);

  return backupPath;
}

/**
 * Menulis hasil ke file lokal menggunakan Rust atomic writer.
 *
 * overwrite harus true jika pengguna sudah mengonfirmasi
 * penggantian file yang ada.
 */
export async function writeLocalTextFile(
  path,
  content,
  options = {}
) {
  if (!path) throw new Error("Output path is required.");

  if (typeof content !== "string") {
    throw new Error("Content must be a string.");
  }

  const {
    backupPath = null,
    overwrite = false,
  } = options;

  const targetExists = await exists(path);

  let backupCreated = null;

  if (targetExists && backupPath) {
    backupCreated = await createLocalBackup(path, backupPath);
  }

  const result = await invoke("write_local_text_file", {
    path,
    content,
    overwrite,
  });

  return {
    path: result.path,
    backupPath: backupCreated,
    size: result.size,
  };
}

/**
 * Membaca file teks langsung dari filesystem.
 * Dipertahankan untuk kebutuhan lain yang sudah menggunakannya.
 */
export async function readTextFileContent(path) {
  if (!path) throw new Error("File path is required.");

  return await readTextFile(path);
}

export function formatFileSize(bytes) {
  if (bytes < 1024) return `${bytes} B`;

  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(2)} KB`;
  }

  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function formatFileError(error) {
  if (typeof error === "string") {
    return error;
  }

  if (error && typeof error === "object") {
    if (error.code && error.message) {
      return `${error.code}: ${error.message}`;
    }

    if (error.message) {
      return error.message;
    }

    try {
      return JSON.stringify(error);
    } catch {
      return "An unexpected error occurred.";
    }
  }

  return String(error);
}
