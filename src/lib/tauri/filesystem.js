import { invoke } from "@tauri-apps/api/core";
import {
  copyFile,
  exists,
  readTextFile,
  stat,
} from "@tauri-apps/plugin-fs";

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

export async function readLocalTextFile(path, maxSizeMb = 50) {
  if (!path) {
    throw new Error("File path is required.");
  }

  return invoke("read_local_text_file", {
    path,
    maxSizeMb,
  });
}

export async function localFileExists(path) {
  if (!path) throw new Error("File path is required.");
  return exists(path);
}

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
      "Backup destination already exists. Choose another path.",
    );
  }

  await copyFile(sourcePath, backupPath);
  return backupPath;
}

export async function writeLocalTextFile(path, content, options = {}) {
  if (!path) throw new Error("Output path is required.");

  if (typeof content !== "string") {
    throw new Error("Content must be a string.");
  }

  const { backupPath = null, overwrite = false } = options;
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

export async function readTextFileContent(path) {
  if (!path) throw new Error("File path is required.");
  return readTextFile(path);
}
