export function formatFileSize(bytes = 0) {
  if (bytes <= 0) return "0 B";

  const units = ["B", "KB", "MB", "GB"];
  const index = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1,
  );
  const size = bytes / Math.pow(1024, index);

  return `${size.toFixed(index === 0 ? 0 : 2)} ${units[index]}`;
}

export function formatPercentage(value = 0) {
  return `${Number(value).toFixed(2)}%`;
}

export function getFileName(path = "") {
  return path.split(/[\\/]/).pop() || path;
}

export function getFileExtension(path = "") {
  const fileName = getFileName(path);
  const index = fileName.lastIndexOf(".");
  return index > 0 ? fileName.slice(index + 1).toLowerCase() : "";
}

export function getParentPath(path = "") {
  const normalized = path.replace(/[\\/]+$/, "");
  const separator = Math.max(
    normalized.lastIndexOf("/"),
    normalized.lastIndexOf("\\"),
  );
  return separator > -1 ? normalized.slice(0, separator) : "";
}

export function getFolderOutputPath(folderPath, suffix = "optimized") {
  const normalized = folderPath.replace(/[\\/]+$/, "");
  const separator = Math.max(
    normalized.lastIndexOf("/"),
    normalized.lastIndexOf("\\"),
  );
  const parent = separator > -1 ? normalized.slice(0, separator) : "";
  const folderName = normalized.slice(separator + 1);
  const delimiter = normalized.includes("\\") ? "\\" : "/";

  return `${parent}${delimiter}${folderName}_${suffix}`;
}

export function getFilesOutputPath(paths, suffix = "optimized") {
  if (!paths.length) return "";

  const parent = getParentPath(paths[0]);
  if (!parent) return "";

  const delimiter = paths[0].includes("\\") ? "\\" : "/";
  return `${parent}${delimiter}${suffix}`;
}

export function formatFileError(error) {
  if (typeof error === "string") {
    return error;
  }

  if (error instanceof Error) {
    return error.message;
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
