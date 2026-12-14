
<script setup>
import { computed } from "vue";

import { formatFileSize } from "../../lib/tauri/filesystem.js";

const props = defineProps({
  originalSize: {
    type: Number,
    default: 0,
  },
  optimizedSize: {
    type: Number,
    default: 0,
  },
});

const percentage = computed(() => {
  if (!props.originalSize) return 0;

  return (
    ((props.originalSize - props.optimizedSize) / props.originalSize) * 100
  );
});

const optimizedWidth = computed(() => {
  if (!props.originalSize) return 0;

  return Math.min(
    100,
    (props.optimizedSize / props.originalSize) * 100,
  );
});
</script>

<template>
  <section class="grid grid-cols-1 gap-3 sm:grid-cols-2">
    <!-- Original -->
    <div class="rounded-xs border border-zinc-200 bg-white p-4">
      <p class="text-xs font-medium text-zinc-500">
        Original size
      </p>

      <p class="mt-2 text-xl font-semibold tracking-tight text-zinc-900">
        {{ formatFileSize(originalSize) }}
      </p>

      <div class="mt-4 h-1.5 overflow-hidden rounded-xs bg-zinc-100">
        <div class="h-full w-full rounded-xs bg-zinc-300"></div>
      </div>

      <p class="mt-2 text-[11px] text-zinc-400">
        Before optimization
      </p>
    </div>

    <!-- Optimized -->
    <div class="rounded-xs border border-zinc-200 bg-white p-4">
      <div class="flex items-center justify-between gap-2">
        <p class="text-xs font-medium text-sky-700">
          Optimized size
        </p>

        <span
          class="text-[11px] font-semibold"
          :class="percentage > 0 ? 'text-sky-600' : 'text-zinc-400'"
        >
          {{ percentage.toFixed(2) }}%
        </span>
      </div>

      <p class="mt-2 text-xl font-semibold tracking-tight text-sky-700">
        {{ formatFileSize(optimizedSize) }}
      </p>

      <div class="mt-4 h-1.5 overflow-hidden rounded-xs bg-sky-50">
        <div
          class="h-full rounded-xs bg-sky-500 transition-all duration-300"
          :style="{ width: `${optimizedWidth}%` }"
        ></div>
      </div>

      <p class="mt-2 text-[11px] text-sky-600/70">
        After optimization
      </p>
    </div>
  </section>
</template>
