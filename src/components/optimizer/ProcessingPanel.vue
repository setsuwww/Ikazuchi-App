<script setup>
import { Settings2 } from "lucide-vue-next";

defineProps({
  rows: {
    type: Array,
    default: () => [
      { label: "Execution", value: "Local" },
      { label: "Original file", value: "Preserved" },
      { label: "Output", value: "Preview" },
    ],
  },
});
</script>

<template>
  <section class="rounded-lg border border-zinc-200 bg-white p-5">
    <div class="flex items-center gap-2">
      <Settings2 :size="16" class="text-zinc-500" />
      <h2 class="text-sm font-semibold text-zinc-900">
        Processing
      </h2>
    </div>

    <div class="mt-4 space-y-3">
      <div
        v-for="row in rows"
        :key="row.label"
        class="flex items-center justify-between"
      >
        <span class="text-xs text-zinc-500">{{ row.label }}</span>
        <span class="text-xs font-medium text-zinc-800">{{ row.value }}</span>
      </div>
    </div>
  </section>
</template>
