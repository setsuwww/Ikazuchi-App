<script setup>
import { FileCode2, CheckCircle2, XCircle, Ban } from "lucide-vue-next";
import { formatFileSize, formatPercentage, getFileName } from "../../lib/optimizer/formatter.js";

defineProps({
    results: {
        type: Array,
        default: () => [],
    },
});

function statusIcon(status) {
    if (status === "success") return CheckCircle2;
    if (status === "failed") return XCircle;
    return Ban;
}

function statusClass(status) {
    return {
        success: "bg-emerald-50 text-emerald-700",
        failed: "bg-red-50 text-red-700",
        cancelled: "bg-neutral-100 text-neutral-600",
    }[status] ?? "bg-neutral-100 text-neutral-600";
}
</script>

<template>
    <section class="overflow-hidden rounded-xl border border-neutral-200 bg-white">
        <div class="border-b border-neutral-100 px-5 py-4">
            <h2 class="text-sm font-semibold text-neutral-900">
                File Results
            </h2>
            <p class="mt-1 text-xs text-neutral-500">
                Detailed optimization results for each file.
            </p>
        </div>

        <div v-if="results.length" class="divide-y divide-neutral-100">
            <div
                v-for="(item, index) in results"
                :key="`${item.sourcePath}-${index}`"
                class="flex flex-col gap-3 px-5 py-4 sm:flex-row sm:items-center"
            >
                <div class="flex min-w-0 flex-1 items-center gap-3">
                    <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-neutral-100 text-neutral-500">
                        <FileCode2 :size="17" />
                    </div>

                    <div class="min-w-0">
                        <p class="truncate text-sm font-medium text-neutral-800">
                            {{ getFileName(item.sourcePath) }}
                        </p>
                        <p class="truncate text-xs text-neutral-400">
                            {{ item.outputPath || item.sourcePath }}
                        </p>
                    </div>
                </div>

                <div class="flex flex-wrap items-center gap-3 sm:justify-end">
                    <div
                        v-if="item.status === 'success'"
                        class="text-right"
                    >
                        <p class="text-xs font-medium text-neutral-700">
                            {{ formatFileSize(item.originalSize) }}
                            →
                            {{ formatFileSize(item.optimizedSize) }}
                        </p>
                        <p class="mt-1 text-[11px] text-emerald-600">
                            Saved {{ formatPercentage(item.savedPercentage) }}
                        </p>
                    </div>

                    <span
                        class="inline-flex items-center gap-1.5 rounded-md px-2.5 py-1.5 text-[11px] font-semibold capitalize"
                        :class="statusClass(item.status)"
                    >
                        <component :is="statusIcon(item.status)" :size="13" />
                        {{ item.status }}
                    </span>
                </div>

                <p
                    v-if="item.error"
                    class="w-full wrap-break-word text-xs text-red-600 sm:pl-12"
                >
                    {{ item.error }}
                </p>
            </div>
        </div>

        <div v-else class="px-5 py-10 text-center text-xs text-neutral-400">
            No results available yet.
        </div>
    </section>
</template>
