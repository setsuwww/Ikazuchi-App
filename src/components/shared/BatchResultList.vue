<script setup>
import { Ban, CheckCircle2, CircleAlert } from "lucide-vue-next";
import { formatFileSize, getFileName } from "../../lib/utils/format";

defineProps({
  title: {
    type: String,
    default: "File results",
  },
  results: {
    type: Array,
    default: () => [],
  },
  successfulCount: {
    type: Number,
    default: 0,
  },
  failedCount: {
    type: Number,
    default: 0,
  },
  showSizes: {
    type: Boolean,
    default: false,
  },
});
</script>

<template>
  <section class="overflow-hidden rounded-xs border border-zinc-200 bg-white">
    <div class="border-b border-zinc-100 px-5 py-4">
      <h2 class="text-sm font-semibold text-zinc-900">{{ title }}</h2>
      <p class="mt-1 text-xs text-zinc-500">
        {{ successfulCount }} successful · {{ failedCount }} failed
      </p>
    </div>

    <div class="divide-y divide-zinc-100">
      <div
        v-for="item in results"
        :key="item.sourcePath"
        v-memo="[item.status, item.outputPath, item.error, item.optimizedSize, showSizes]"
        class="flex items-center gap-3 px-5 py-3"
      >
        <CheckCircle2
          v-if="item.status === 'success'"
          :size="16"
          class="mt-0.5 shrink-0 text-emerald-600"
        />
        <CircleAlert
          v-else-if="item.status === 'failed'"
          :size="16"
          class="mt-0.5 shrink-0 text-red-600"
        />
        <Ban v-else :size="16" class="mt-0.5 shrink-0 text-zinc-400" />

        <div class="min-w-0 flex-1">
          <p class="truncate text-xs font-medium text-zinc-800">
            {{ getFileName(item.sourcePath) }}
          </p>

          <p
            v-if="item.outputPath"
            class="mt-0.5 break-all text-[11px] text-zinc-400"
          >
            {{ item.outputPath }}
          </p>

          <p v-if="item.error" class="mt-0.5 text-[11px] text-red-500">
            {{ item.error }}
          </p>
        </div>

        <div
          v-if="showSizes && item.status === 'success'"
          class="shrink-0 text-right"
        >
          <p class="text-xs font-medium text-zinc-700">
            {{ formatFileSize(item.optimizedSize || 0) }}
          </p>
          <p class="mt-1 text-[11px] text-emerald-600">
            -{{ (item.savedPercentage || 0).toFixed(2) }}%
          </p>
        </div>

        <span
          v-else
          class="shrink-0 text-[10px] font-medium uppercase text-zinc-400"
        >
          {{ item.status }}
        </span>
      </div>
    </div>
  </section>
</template>
