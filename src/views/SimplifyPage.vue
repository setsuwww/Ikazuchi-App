<script setup>
import {
    computed,
    onBeforeUnmount,
    onMounted,
    reactive,
    ref,
    watch,
} from "vue";
import {
    Ban,
    Check,
    CheckCircle2,
    CircleAlert,
    Code2,
    FileText,
    FolderCheck,
    Gauge,
    LoaderCircle,
    WandSparkles,
} from "lucide-vue-next";
import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";

import PageHeader from "../components/shared/PageHeader.vue";
import SimplifySourceCard from "../components/simplify/SimplifySourceCard.vue";
import SimplifyQueueTable from "../components/simplify/SimplifyQueueTable.vue";
import SimplifyIdeWorkspace from "../components/simplify/SimplifyIdeWorkspace.vue";
import SimplifyConfirmModal from "../components/simplify/SimplifyConfirmModal.vue";
import ResultMetric from "../components/optimizer/ResultMetric.vue";

import {
    readLocalTextFile,
    formatFileSize,
    formatFileError,
} from "../lib/tauri/filesystem.js";
import {
    scanLocalFolder,
    startBatchSimplification,
    cancelBatchOptimization,
    cancelBatchSimplification,
} from "../lib/tauri/commands.js";
import { simplifyCode } from "../lib/tauri/simplify.js";
import { getSettings } from "../lib/tauri/store.js";
import { useBatchProcessor } from "../composables/useBatchProcessor.js";

const files = ref([]);
const activeId = ref("");
const singleLoading = ref(false);
const simplifyingAll = ref(false);
const cancelRequested = ref(false);
const uiError = ref("");

const simplifyProgress = reactive({
    completed: 0,
    total: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
});

let unlistenDrop = null;

const supportedSimplifyExtensions = new Set([
    "js",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "tsx",
]);

const languageLabels = {
    js: "javascript",
    mjs: "javascript",
    cjs: "javascript",
    jsx: "jsx",
    ts: "typescript",
    tsx: "tsx",
};

const batch = useBatchProcessor({
    mode: "simplifier",
    runBatch: startBatchSimplification,
    cancelBatch: cancelBatchSimplification || cancelBatchOptimization,
    progressEvent: "batch-simplification-progress",
    scanFolder: scanLocalFolder,
    supportedExtensions: ["js", "mjs", "cjs", "jsx", "ts", "tsx"],
    getMaxSizeMb: async () => {
        const settings = await getSettings();
        return settings.processing.maxFileSize;
    },
    outputSuffix: "simplified",
    formatError: formatFileError,
});

const batchState = batch.state;
const batchFiles = computed(() => batchState.files);
const sourceRoot = computed(() => batchState.sourceRoot);
const outputDir = computed(() => batchState.outputDir);
const batchProcessing = computed(() => batchState.processing);
const batchCancelling = computed(() => batchState.cancelling);
const batchScanning = computed(() => batchState.scanning);
const batchError = computed(() => batchState.errorMessage);
const batchSuccess = computed(() => batchState.successMessage);
const batchProgress = computed(() => batchState.batchProgress);
const batchResult = computed(() => batchState.batchResult);
const showConfirmModal = computed(() => batchState.showConfirmModal);

const {
    totalFiles,
    progressPercentage: batchProgressPercentage,
    successfulResults,
    failedResults,
    totalOriginalSize: batchOriginalSize,
    totalOptimizedSize: batchOptimizedSize,
    totalSavedBytes: batchSavedBytes,
} = batch;

const {
    handleBrowseFiles,
    handleBrowseFolder,
    removeFile: removeBatchFile,
    clearFiles: clearBatchFiles,
    cancelConfirmation,
    executeBatch,
} = batch;

const activeFile = computed(
    () => files.value.find((file) => file.id === activeId.value) ?? null,
);

const canSimplifyActiveFile = computed(() =>
    Boolean(
        activeFile.value &&
        supportedSimplifyExtensions.has(activeFile.value.extension),
    ),
);

const isBusy = computed(() => simplifyingAll.value || batchProcessing.value);

const hasSimplifiedFiles = computed(() =>
    files.value.some((file) => Boolean(file.simplifiedContent)),
);

const displayProgress = computed(() => {
    if (batchProcessing.value || batchProgress.value.completed > 0) {
        return {
            active: batchProcessing.value,
            percentage: batchProgressPercentage.value,
            ...batchProgress.value,
        };
    }

    const total = simplifyProgress.total || 1;
    return {
        active: simplifyingAll.value,
        percentage: Math.round((simplifyProgress.completed / total) * 100),
        ...simplifyProgress,
    };
});

const summaryOriginalSize = computed(() =>
    batchResult.value
        ? batchOriginalSize.value
        : files.value.reduce((sum, f) => sum + (f.originalSize || 0), 0),
);

const summarySimplifiedSize = computed(() =>
    batchResult.value
        ? batchOptimizedSize.value
        : files.value.reduce(
              (sum, f) => sum + (f.simplifiedSize || f.originalSize || 0),
              0,
          ),
);

const summarySavedBytes = computed(() =>
    batchResult.value
        ? batchSavedBytes.value
        : Math.max(0, summaryOriginalSize.value - summarySimplifiedSize.value),
);

const summarySavedPercentage = computed(() => {
    if (!summaryOriginalSize.value) return 0;
    return (summarySavedBytes.value / summaryOriginalSize.value) * 100;
});

function getFileName(path) {
    return path.split(/[\\/]/).pop() || path;
}

function getExtension(name) {
    const index = name.lastIndexOf(".");
    return index >= 0 ? name.slice(index + 1).toLowerCase() : "";
}

function normalizeContent(result) {
    if (typeof result === "string") return result;
    if (typeof result?.content === "string") return result.content;
    if (typeof result?.text === "string") return result.text;
    return "";
}

// Keep workspace files synced with the unified queue paths
watch(
    batchFiles,
    async (paths) => {
        const pathSet = new Set(paths);
        files.value = files.value.filter((file) => pathSet.has(file.path));

        if (
            activeId.value &&
            !files.value.some((file) => file.id === activeId.value)
        ) {
            activeId.value = files.value[0]?.id ?? "";
        }

        for (const path of paths) {
            if (files.value.some((file) => file.path === path)) continue;

            const name = getFileName(path);
            const extension = getExtension(name);
            if (!supportedSimplifyExtensions.has(extension)) continue;

            try {
                const rawContent = await readLocalTextFile(path);
                if (!batchFiles.value.includes(path)) continue;

                const content = normalizeContent(rawContent);
                const entry = {
                    id: crypto.randomUUID(),
                    path,
                    name,
                    extension,
                    language: languageLabels[extension] || "javascript",
                    originalContent: content,
                    content,
                    simplifiedContent: "",
                    originalSize: new Blob([content]).size,
                    simplifiedSize: 0,
                    status: "idle",
                    error: "",
                    modified: false,
                };

                files.value.push(entry);
                if (!activeId.value) activeId.value = entry.id;
            } catch (error) {
                uiError.value = formatFileError(error);
            }
        }
    },
    { deep: true },
);

function handleSelectFile(id) {
    activeId.value = id;
}

function handleRemoveFile(file) {
    removeBatchFile(file.path);
}

function handleClearAll() {
    clearBatchFiles();
    uiError.value = "";
    Object.assign(simplifyProgress, {
        completed: 0,
        total: 0,
        succeeded: 0,
        failed: 0,
        cancelled: 0,
        sourcePath: "",
    });
}

function handleSourceChange(value) {
    if (!activeFile.value) return;
    activeFile.value.content = value;
    activeFile.value.originalSize = new Blob([value]).size;
    activeFile.value.modified = value !== activeFile.value.originalContent;
}

function handleSimplifiedChange(value) {
    if (!activeFile.value) return;
    activeFile.value.simplifiedContent = value;
    activeFile.value.simplifiedSize = new Blob([value]).size;
}

function handleResetActive() {
    if (!activeFile.value) return;
    activeFile.value.content = activeFile.value.originalContent;
    activeFile.value.originalSize = new Blob([
        activeFile.value.originalContent,
    ]).size;
    activeFile.value.modified = false;
}

async function handleSimplifyActive() {
    if (!activeFile.value || !activeFile.value.content.trim()) return;
    if (!canSimplifyActiveFile.value || singleLoading.value || isBusy.value)
        return;

    singleLoading.value = true;
    uiError.value = "";
    activeFile.value.status = "simplifying";

    try {
        const result = await simplifyCode(
            activeFile.value.content,
            activeFile.value.extension,
        );
        if (!result?.success) throw new Error("Simplification failed.");

        activeFile.value.simplifiedContent = result.simplifiedCode;
        activeFile.value.simplifiedSize = new Blob([
            result.simplifiedCode,
        ]).size;
        activeFile.value.status = "simplified";
        activeFile.value.error = "";
    } catch (error) {
        const msg = formatFileError(error);
        activeFile.value.status = "error";
        activeFile.value.error = msg;
        uiError.value = msg;
    } finally {
        singleLoading.value = false;
    }
}

function handleApplyActive() {
    if (!activeFile.value || !activeFile.value.simplifiedContent) return;
    activeFile.value.content = activeFile.value.simplifiedContent;
    activeFile.value.modified =
        activeFile.value.content !== activeFile.value.originalContent;
    activeFile.value.status = "applied";
}

async function handleSimplifyAll() {
    if (!files.value.length || isBusy.value) return;

    simplifyingAll.value = true;
    cancelRequested.value = false;
    uiError.value = "";

    Object.assign(simplifyProgress, {
        completed: 0,
        total: files.value.length,
        succeeded: 0,
        failed: 0,
        cancelled: 0,
        sourcePath: "",
    });

    for (const file of files.value) {
        if (cancelRequested.value) {
            simplifyProgress.cancelled += 1;
            simplifyProgress.completed += 1;
            continue;
        }

        simplifyProgress.sourcePath = file.path;
        file.status = "simplifying";

        try {
            const result = await simplifyCode(file.content, file.extension);
            if (!result?.success) throw new Error("Simplification failed.");

            file.simplifiedContent = result.simplifiedCode;
            file.simplifiedSize = new Blob([result.simplifiedCode]).size;
            file.status = "simplified";
            file.error = "";
            simplifyProgress.succeeded += 1;
        } catch (error) {
            file.status = "error";
            file.error = formatFileError(error);
            simplifyProgress.failed += 1;
        }

        simplifyProgress.completed += 1;
    }

    simplifyProgress.sourcePath = "";
    simplifyingAll.value = false;
}

function handleApplyAll() {
    if (!files.value.length || isBusy.value) return;

    for (const file of files.value) {
        if (file.simplifiedContent) {
            file.content = file.simplifiedContent;
            file.modified = file.content !== file.originalContent;
            file.status = "applied";
        }
    }

    batch.startBatch();
}

async function handleConfirmExport() {
    if (batchProcessing.value || !batchFiles.value.length) return;
    await executeBatch();
}

async function handleCancelActiveRun() {
    if (simplifyingAll.value) {
        cancelRequested.value = true;
    } else if (batchProcessing.value) {
        await batch.cancelProcessing();
    }
}

async function setupDropListener() {
    if (!isTauri()) return;

    try {
        const webview = getCurrentWebview();
        unlistenDrop = await webview.onDragDropEvent((event) => {
            if (event.payload.type !== "drop" || isBusy.value) return;

            const paths = (event.payload.paths ?? []).filter((p) =>
                supportedSimplifyExtensions.has(getExtension(getFileName(p))),
            );
            if (!paths.length) return;

            for (const path of paths) {
                if (!batchState.files.includes(path)) {
                    batchState.files.push(path);
                }
            }
        });
    } catch (error) {
        console.error("Unable to register native drop listener:", error);
    }
}

onMounted(setupDropListener);
onBeforeUnmount(() => unlistenDrop?.());
</script>

<template>
    <section class="mx-auto max-w-350 space-y-7 p-8">
        <PageHeader
            :icon="WandSparkles"
            title="Code Simplify"
            subtitle="Analyze and simplify your source code locally while preserving its behavior."
            badge="AST-powered analysis"
        />

        <div class="space-y-5">
            <!-- 1. Source Input (Single Unified Entry) -->
            <SimplifySourceCard
                :total-files="totalFiles"
                :disabled="isBusy"
                :scanning="batchScanning"
                @browse-files="handleBrowseFiles"
                @browse-folder="handleBrowseFolder"
            />

            <!-- 2. Unified Queue Table -->
            <SimplifyQueueTable
                :files="files"
                :active-id="activeId"
                :disabled="isBusy"
                @select="handleSelectFile"
                @remove="handleRemoveFile"
                @clear="handleClearAll"
            />

            <!-- 3. Output Location -->
            <section class="rounded-lg border border-zinc-200 bg-white p-5">
                <div class="flex items-start gap-3">
                    <div
                        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-xs bg-lime-50 text-lime-600"
                    >
                        <FolderCheck :size="17" />
                    </div>

                    <div class="min-w-0 flex-1">
                        <h2 class="text-sm font-semibold text-zinc-900">
                            Output location
                        </h2>
                        <p class="mt-1 text-xs leading-5 text-zinc-500">
                            Original files remain unchanged. Applied outputs are
                            exported into a separate directory.
                        </p>

                        <div
                            v-if="outputDir"
                            class="mt-3 break-all rounded-full bg-zinc-100 px-3 py-2.5 font-mono text-xs text-zinc-600"
                        >
                            {{ outputDir }}
                        </div>

                        <p v-else class="mt-3 text-xs text-zinc-400">
                            Output location will be determined after selecting
                            source files.
                        </p>

                        <p class="mt-2 text-[11px] text-zinc-400">
                            {{
                                sourceRoot
                                    ? "Folder mode · Preserve nested directory structure"
                                    : "File mode · Save simplified files in a separate directory"
                            }}
                        </p>
                    </div>
                </div>
            </section>

            <!-- Notices -->
            <div
                v-if="uiError || batchError"
                class="flex items-start gap-3 rounded-xs border border-red-200 bg-red-50 p-4"
            >
                <CircleAlert :size="17" class="mt-0.5 shrink-0 text-red-600" />
                <div class="min-w-0">
                    <p class="text-xs font-semibold text-red-800">
                        Simplification failed
                    </p>
                    <p class="mt-1 text-xs text-red-700">
                        {{ uiError || batchError }}
                    </p>
                </div>
            </div>

            <div
                v-if="batchSuccess"
                class="flex items-start gap-3 rounded-xs border border-emerald-200 bg-emerald-50 p-4"
            >
                <CheckCircle2
                    :size="17"
                    class="mt-0.5 shrink-0 text-emerald-600"
                />
                <div class="min-w-0">
                    <p class="text-xs font-semibold text-emerald-800">
                        {{ batchSuccess }}
                    </p>
                    <p class="mt-1 text-xs text-emerald-700">
                        Your original source files have not been modified.
                    </p>
                </div>
            </div>

            <!-- 4. Controls: Simplify All & Apply All -->
            <section class="rounded-lg border border-zinc-200 bg-white p-5">
                <div
                    class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"
                >
                    <div>
                        <h2 class="text-sm font-semibold text-zinc-900">
                            Simplify & Apply
                        </h2>
                        <p class="mt-1 text-xs text-zinc-500">
                            Simplify all queued files to preview in the IDE,
                            then apply to export to the output path.
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2">
                        <button
                            v-if="isBusy"
                            type="button"
                            :disabled="batchCancelling"
                            class="button-outline inline-flex text-xs h-9 gap-2 px-4 items-center justify-center rounded-full"
                            @click="handleCancelActiveRun"
                        >
                            <Ban :size="14" />
                            {{ batchCancelling ? "Cancelling..." : "Cancel" }}
                        </button>

                        <button
                            type="button"
                            :disabled="
                                !files.length || isBusy || !hasSimplifiedFiles
                            "
                            class="button-outline inline-flex text-xs h-9 gap-2 px-4 items-center justify-center rounded-full"
                            @click="handleApplyAll"
                        >
                            <LoaderCircle
                                v-if="batchProcessing"
                                :size="15"
                                class="animate-spin"
                            />
                            <Check v-else :size="14" />
                            {{ batchProcessing ? "Applying..." : "Apply All" }}
                        </button>

                        <button
                            type="button"
                            :disabled="!files.length || isBusy"
                            class="button-primary inline-flex text-xs h-9 gap-2 px-4 items-center justify-center rounded-full"
                            @click="handleSimplifyAll"
                        >
                            <LoaderCircle
                                v-if="simplifyingAll"
                                :size="15"
                                class="animate-spin"
                            />
                            <WandSparkles v-else :size="14" />
                            {{
                                simplifyingAll
                                    ? "Simplifying..."
                                    : "Simplify All"
                            }}
                        </button>
                    </div>
                </div>
            </section>

            <!-- 5. Progress -->
            <section
                v-if="displayProgress.active || displayProgress.completed > 0"
                class="rounded-lg border border-zinc-200 bg-white p-5 shadow-xs"
            >
                <div class="flex items-center justify-between gap-3">
                    <div>
                        <h2 class="text-sm font-semibold text-zinc-900">
                            Processing progress
                        </h2>
                        <p class="mt-0.5 text-xs text-zinc-500">
                            {{ displayProgress.completed }} of
                            {{ displayProgress.total }} files completed
                        </p>
                    </div>

                    <span
                        class="inline-flex items-center rounded-xs border border-violet-200 bg-violet-50 px-2.5 py-1 text-xs font-semibold tabular-nums text-violet-700"
                    >
                        {{ displayProgress.percentage }}%
                    </span>
                </div>

                <div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
                    <div
                        class="flex items-center gap-3 rounded-lg bg-emerald-50/70 py-2 pl-4"
                    >
                        <div class="min-w-0">
                            <p
                                class="text-lg leading-tight font-semibold tabular-nums text-emerald-700"
                            >
                                {{ displayProgress.succeeded }}
                            </p>
                            <p
                                class="text-[11px] font-medium text-emerald-600/90"
                            >
                                Succeeded
                            </p>
                        </div>
                    </div>

                    <div
                        class="flex items-center gap-3 rounded-lg bg-amber-50/70 py-2 pl-4"
                    >
                        <div class="min-w-0">
                            <p
                                class="text-lg leading-tight font-semibold tabular-nums text-amber-700"
                            >
                                {{ displayProgress.cancelled }}
                            </p>
                            <p
                                class="text-[11px] font-medium text-amber-600/90"
                            >
                                Cancelled
                            </p>
                        </div>
                    </div>

                    <div
                        class="flex items-center gap-3 rounded-lg bg-rose-50/70 py-2 pl-4"
                    >
                        <div class="min-w-0">
                            <p
                                class="text-lg leading-tight font-semibold tabular-nums text-rose-700"
                            >
                                {{ displayProgress.failed }}
                            </p>
                            <p class="text-[11px] font-medium text-rose-600/90">
                                Failed
                            </p>
                        </div>
                    </div>
                </div>

                <div
                    v-if="displayProgress.sourcePath"
                    class="mt-4 flex items-center gap-2 border-t border-zinc-100 pt-3 text-xs text-zinc-500"
                >
                    <span class="truncate">
                        Processing:
                        <span class="font-medium text-zinc-700">
                            {{ getFileName(displayProgress.sourcePath) }}
                        </span>
                    </span>
                </div>
            </section>

            <!-- 6. Size Summary -->
            <section
                v-if="hasSimplifiedFiles || batchResult"
                class="grid grid-cols-1 gap-3 sm:grid-cols-3"
            >
                <ResultMetric
                    :icon="FileText"
                    label="Original size"
                    :value="formatFileSize(summaryOriginalSize)"
                />

                <ResultMetric
                    :icon="Code2"
                    label="Simplified size"
                    :value="formatFileSize(summarySimplifiedSize)"
                />

                <ResultMetric
                    :icon="Gauge"
                    label="Space saved"
                    :value="`${summarySavedPercentage.toFixed(2)}%`"
                    :detail="`${formatFileSize(summarySavedBytes)} saved`"
                    accent
                />
            </section>

            <!-- 7. IDE Comparison Workspace (Tabs scrollable left/right, editable) -->
            <SimplifyIdeWorkspace
                :files="files"
                :active-file="activeFile"
                :active-id="activeId"
                :can-simplify="canSimplifyActiveFile"
                :loading="singleLoading"
                :disabled="isBusy"
                @select="handleSelectFile"
                @remove="handleRemoveFile"
                @update:source="handleSourceChange"
                @update:simplified="handleSimplifiedChange"
                @reset="handleResetActive"
                @simplify="handleSimplifyActive"
                @apply="handleApplyActive"
            />

            <!-- Export Result Breakdown -->
            <section
                v-if="batchResult?.results?.length"
                class="overflow-hidden rounded-xs border border-zinc-200 bg-white"
            >
                <div class="border-b border-zinc-100 px-5 py-4">
                    <h2 class="text-sm font-semibold text-zinc-900">
                        Exported files
                    </h2>
                    <p class="mt-1 text-xs text-zinc-500">
                        {{ successfulResults.length }} successful ·
                        {{ failedResults.length }} failed
                    </p>
                </div>

                <div class="divide-y divide-zinc-100">
                    <div
                        v-for="item in batchResult.results"
                        :key="item.sourcePath"
                        class="flex items-center gap-3 px-5 py-3"
                    >
                        <CheckCircle2
                            v-if="item.status === 'success'"
                            :size="16"
                            class="shrink-0 text-emerald-600"
                        />
                        <CircleAlert
                            v-else-if="item.status === 'failed'"
                            :size="16"
                            class="shrink-0 text-red-600"
                        />
                        <Ban v-else :size="16" class="shrink-0 text-zinc-400" />

                        <div class="min-w-0 flex-1">
                            <p
                                class="truncate text-xs font-medium text-zinc-800"
                            >
                                {{ getFileName(item.sourcePath) }}
                            </p>
                            <p
                                v-if="item.outputPath"
                                class="mt-0.5 break-all text-[11px] text-zinc-400"
                            >
                                {{ item.outputPath }}
                            </p>
                            <p
                                v-if="item.error"
                                class="mt-0.5 text-[11px] text-red-500"
                            >
                                {{ item.error }}
                            </p>
                        </div>

                        <span
                            class="shrink-0 text-[10px] font-medium uppercase text-zinc-400"
                        >
                            {{ item.status }}
                        </span>
                    </div>
                </div>
            </section>
        </div>

        <!-- Confirmation Modal -->
        <SimplifyConfirmModal
            :open="showConfirmModal"
            :file-count="batchFiles.length"
            :source-root="sourceRoot"
            :output-dir="outputDir"
            @cancel="cancelConfirmation"
            @confirm="handleConfirmExport"
        />
    </section>
</template>
