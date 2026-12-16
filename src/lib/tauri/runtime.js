const eventListeners = new Map();
const virtualFiles = new Map();

export function isTauriRuntime() {
  return (
    typeof window !== "undefined" &&
    Boolean(window.__TAURI_INTERNALS__)
  );
}

export function normalizePath(path) {
  return String(path || "")
    .replace(/\\/g, "/")
    .replace(/\/+/g, "/")
    .replace(/\/$/, "") || "/";
}

export function getPathFileName(path) {
  const normalized = normalizePath(path);
  return normalized.split("/").pop() || normalized;
}

export function getPathExtension(path) {
  const name = getPathFileName(path);
  const idx = name.lastIndexOf(".");
  return idx > 0 ? name.slice(idx + 1).toLowerCase() : "";
}

export function registerVirtualFile(path, content, options = {}) {
  const normalized = normalizePath(path);
  const text = typeof content === "string" ? content : "";
  const size =
    typeof options.size === "number"
      ? options.size
      : new TextEncoder().encode(text).length;
  const now = new Date();

  const entry = {
    path: normalized,
    name: getPathFileName(normalized),
    extension: getPathExtension(normalized),
    content: text,
    size,
    modifiedAt: options.modifiedAt ?? now,
    createdAt: options.createdAt ?? now,
  };

  virtualFiles.set(normalized, entry);
  return entry;
}

export function getVirtualFile(path) {
  return virtualFiles.get(normalizePath(path)) ?? null;
}

export function hasVirtualFile(path) {
  return virtualFiles.has(normalizePath(path));
}

export function isVirtualDirectory(path) {
  const normalized = normalizePath(path);
  const prefix = normalized === "/" ? "/" : `${normalized}/`;

  for (const key of virtualFiles.keys()) {
    if (key.startsWith(prefix)) {
      return true;
    }
  }
  return false;
}

export function listVirtualFolder(folderPath) {
  const normalized = normalizePath(folderPath);
  const prefix = normalized === "/" ? "/" : `${normalized}/`;
  const results = [];

  for (const key of virtualFiles.keys()) {
    if (key.startsWith(prefix)) {
      results.push(key);
    }
  }

  return results.sort();
}

export function copyVirtualFile(sourcePath, targetPath) {
  const source = getVirtualFile(sourcePath);
  if (!source) {
    throw new Error("Source file does not exist.");
  }

  return registerVirtualFile(targetPath, source.content, {
    size: source.size,
  });
}

export function emitEvent(eventName, payload) {
  const listeners = eventListeners.get(eventName);
  if (!listeners) return;

  for (const handler of [...listeners]) {
    try {
      handler({ event: eventName, payload });
    } catch (error) {
      console.error(`Error in event listener for ${eventName}:`, error);
    }
  }
}

export async function listenEvent(eventName, handler) {
  if (isTauriRuntime()) {
    const { listen } = await import("@tauri-apps/api/event");
    return await listen(eventName, handler);
  }

  if (!eventListeners.has(eventName)) {
    eventListeners.set(eventName, new Set());
  }

  const listeners = eventListeners.get(eventName);
  listeners.add(handler);

  return () => {
    listeners.delete(handler);
    if (listeners.size === 0) {
      eventListeners.delete(eventName);
    }
  };
}

export function openBrowserFilePicker({
  multiple = false,
  directory = false,
  accept = "",
} = {}) {
  return new Promise((resolve) => {
    if (typeof document === "undefined") {
      resolve(null);
      return;
    }

    const input = document.createElement("input");
    input.type = "file";
    input.style.display = "none";

    if (multiple) {
      input.multiple = true;
    }

    if (directory) {
      input.webkitdirectory = true;
      input.setAttribute("webkitdirectory", "");
      input.setAttribute("directory", "");
    } else if (accept) {
      input.accept = accept;
    }

    let settled = false;

    const cleanup = () => {
      input.remove();
      window.removeEventListener("focus", handleWindowFocus);
    };

    const finish = (value) => {
      if (settled) return;
      settled = true;
      cleanup();
      resolve(value);
    };

    const handleWindowFocus = () => {
      setTimeout(() => {
        if (!settled && (!input.files || input.files.length === 0)) {
          finish(null);
        }
      }, 400);
    };

    input.addEventListener("cancel", () => finish(null));

    input.addEventListener("change", async () => {
      const fileList = Array.from(input.files || []);
      if (!fileList.length) {
        finish(null);
        return;
      }

      try {
        if (directory) {
          const firstRel =
            fileList[0].webkitRelativePath || fileList[0].name;
          const rootName = firstRel.split("/")[0] || "project";
          const rootPath = `/workspace/${rootName}`;

          await Promise.all(
            fileList.map(async (file) => {
              const rel = file.webkitRelativePath || `${rootName}/${file.name}`;
              const content = await file.text();
              registerVirtualFile(`/workspace/${rel}`, content, {
                size: file.size,
                modifiedAt: new Date(file.lastModified || Date.now()),
              });
            }),
          );

          finish(rootPath);
          return;
        }

        const paths = await Promise.all(
          fileList.map(async (file) => {
            const path = `/workspace/${file.name}`;
            const content = await file.text();
            registerVirtualFile(path, content, {
              size: file.size,
              modifiedAt: new Date(file.lastModified || Date.now()),
            });
            return path;
          }),
        );

        finish(multiple ? paths : paths[0] ?? null);
      } catch (error) {
        console.error("Failed to read selected files:", error);
        finish(null);
      }
    });

    document.body.appendChild(input);
    window.addEventListener("focus", handleWindowFocus, { once: true });
    input.click();
  });
}

async function readEntryRecursively(entry, basePath, rootNames) {
  if (entry.isFile) {
    await new Promise((resolve) => {
      entry.file(
        async (file) => {
          try {
            const content = await file.text();
            const fullPath = `${basePath}/${entry.name}`;
            registerVirtualFile(fullPath, content, {
              size: file.size,
              modifiedAt: new Date(file.lastModified || Date.now()),
            });
            rootNames.add(fullPath);
          } catch (error) {
            console.error("Failed to read dropped file:", error);
          }
          resolve();
        },
        () => resolve(),
      );
    });
    return;
  }

  if (entry.isDirectory) {
    const dirPath = `${basePath}/${entry.name}`;
    rootNames.add(dirPath);
    const reader = entry.createReader();

    const readAllEntries = () =>
      new Promise((resolve) => {
        const all = [];
        const readBatch = () => {
          reader.readEntries(
            (batch) => {
              if (!batch.length) {
                resolve(all);
              } else {
                all.push(...batch);
                readBatch();
              }
            },
            () => resolve(all),
          );
        };
        readBatch();
      });

    const children = await readAllEntries();
    for (const child of children) {
      await readEntryRecursively(child, dirPath, new Set());
    }
  }
}

export async function registerDropListener(onDropPaths) {
  if (isTauriRuntime()) {
    const { getCurrentWebview } = await import("@tauri-apps/api/webview");
    return await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type !== "drop") return;
      onDropPaths(event.payload.paths ?? []);
    });
  }

  if (typeof window === "undefined") {
    return () => {};
  }

  const handleDragOver = (event) => {
    event.preventDefault();
  };

  const handleDrop = async (event) => {
    event.preventDefault();
    const dt = event.dataTransfer;
    if (!dt) return;

    const topLevelPaths = new Set();
    const items = Array.from(dt.items || []);
    const entries = items
      .map((item) => item.webkitGetAsEntry?.())
      .filter(Boolean);

    if (entries.length) {
      for (const entry of entries) {
        await readEntryRecursively(entry, "/dropped", topLevelPaths);
      }
    } else {
      const files = Array.from(dt.files || []);
      for (const file of files) {
        const content = await file.text();
        const path = `/dropped/${file.name}`;
        registerVirtualFile(path, content, {
          size: file.size,
          modifiedAt: new Date(file.lastModified || Date.now()),
        });
        topLevelPaths.add(path);
      }
    }

    if (topLevelPaths.size > 0) {
      onDropPaths([...topLevelPaths]);
    }
  };

  window.addEventListener("dragover", handleDragOver);
  window.addEventListener("drop", handleDrop);

  return () => {
    window.removeEventListener("dragover", handleDragOver);
    window.removeEventListener("drop", handleDrop);
  };
}
