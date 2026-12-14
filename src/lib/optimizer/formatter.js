export function formatFileSize(bytes = 0) {
    if (bytes <= 0) return "0 B";

    const units = ["B", "KB", "MB", "GB"];
    const index = Math.min(
        Math.floor(Math.log(bytes) / Math.log(1024)),
        units.length - 1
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

    return index > 0
        ? fileName.slice(index + 1).toLowerCase()
        : "";
}

export function getSavedBytes(original = 0, optimized = 0) {
    return Math.max(0, original - optimized);
}
