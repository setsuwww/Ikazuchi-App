<script setup>
import { computed } from "vue";
import { CheckCircle2, HardDrive, TrendingDown } from "lucide-vue-next";

import { formatFileSize, formatPercentage } from "../../lib/optimizer/formatter.js";

const props = defineProps({
    result: {
        type: Object,
        default: null,
    },
});

const successfulResults = computed(() =>
    props.result?.results?.filter(item => item.status === "success") ?? []
);

const totalOriginal = computed(() =>
    successfulResults.value.reduce(
        (total, item) => total + (item.originalSize ?? 0),
        0
    )
);

const totalOptimized = computed(() =>
    successfulResults.value.reduce(
        (total, item) => total + (item.optimizedSize ?? 0),
        0
    )
);

const savedBytes = computed(() =>
    totalOriginal.value - totalOptimized.value
);

const savedPercentage = computed(() =>
    totalOriginal.value > 0
        ? (savedBytes.value / totalOriginal.value) * 100
        : 0
);
</script>

<template>
    <section
        v-if="result"
        class="rounded-xl border border-neutral-200 bg-white p-5"
    >
        <div class="flex items-center gap-2">
            <CheckCircle2 :size="18" class="text-emerald-600" />
            <h2 class="text-sm font-semibold text-neutral-900">
                Optimization Summary
            </h2>
        </div>

        <div class="mt-5 grid grid-cols-1 gap-3 sm:grid-cols-3">
            <div class="rounded-lg border border-neutral-100 p-4">
                <div class="flex items-center gap-2 text-neutral-500">
                    <HardDrive :size="15" />
                    <span class="text-xs">Original Size</span>
                </div>
                <p class="mt-3 text-xl font-semibold text-neutral-900">
                    {{ formatFileSize(totalOriginal) }}
                </p>
            </div>

            <div class="rounded-lg border border-neutral-100 p-4">
                <div class="flex items-center gap-2 text-neutral-500">
                    <HardDrive :size="15" />
                    <span class="text-xs">Optimized Size</span>
                </div>
                <p class="mt-3 text-xl font-semibold text-neutral-900">
                    {{ formatFileSize(totalOptimized) }}
                </p>
            </div>

            <div class="rounded-lg border border-emerald-100 bg-emerald-50/50 p-4">
                <div class="flex items-center gap-2 text-emerald-700">
                    <TrendingDown :size="15" />
                    <span class="text-xs">Space Saved</span>
                </div>
                <p class="mt-3 text-xl font-semibold text-emerald-800">
                    {{ formatFileSize(savedBytes) }}
                </p>
                <p class="mt-1 text-xs text-emerald-700">
                    {{ formatPercentage(savedPercentage) }} reduction
                </p>
            </div>
        </div>

        <div class="mt-4 flex flex-wrap gap-4 text-xs text-neutral-500">
            <span>{{ result.totalFiles }} total files</span>
            <span>{{ result.succeeded }} succeeded</span>
            <span>{{ result.failed }} failed</span>
            <span>{{ result.cancelled }} cancelled</span>
        </div>
    </section>
</template>
