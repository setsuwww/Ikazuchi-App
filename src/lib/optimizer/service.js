import { listen } from "@tauri-apps/api/event";

import {
    scanLocalFolder,
    startBatchOptimization,
    cancelBatchOptimization,
} from "../tauri/commands.js";

import { MINIFY_PROGRESS_EVENT } from "./constants.js";

export async function scanFolder(path) {
    return await scanLocalFolder(path);
}

export function createBatchId() {
    return `minify-${Date.now()}-${Math.random().toString(36).slice(2, 9)}`;
}

export async function runBatchOptimization(options, onProgress = () => {}) {
    const {
        paths,
        outputDir = null,
        sourceRoot = null,
        outputMode = "directory",
        maxSizeMb = 50,
        batchId = createBatchId(),
    } = options;

    const unlisten = await listen(MINIFY_PROGRESS_EVENT, (event) => {
        const payload = event.payload;

        if (payload?.batchId !== batchId) return;

        onProgress(payload);
    });

    try {
        const result = await startBatchOptimization({
            batchId,
            paths,
            outputDir,
            sourceRoot,
            outputMode,
            maxSizeMb,
        });

        return result;
    } finally {
        unlisten();
    }
}

export async function cancelBatch(batchId) {
    return await cancelBatchOptimization(batchId);
}
