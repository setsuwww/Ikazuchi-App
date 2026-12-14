<script setup>
import { Zap } from "lucide-vue-next";

defineProps({
  icon: {
    type: [Object, Function],
    default: Zap,
  },
  title: {
    type: String,
    required: true,
  },
  subtitle: {
    type: String,
    default: "",
  },
  badge: {
    type: String,
    default: "",
  },
});
</script>

<template>
  <header class="flex flex-col justify-between gap-4 sm:flex-row sm:items-center">
    <div class="flex items-center gap-3">
      <div class="flex size-10 shrink-0 items-center justify-center rounded-sm bg-linear-to-br from-violet-700 to-purple-500 text-violet-50">
        <component :is="icon" :size="21" />
      </div>

      <div class="min-w-0">
        <h1 class="text-xl font-semibold tracking-tight text-zinc-700">
          {{ title }}
        </h1>

        <p v-if="subtitle" class="mt-1 text-sm text-zinc-500">
          {{ subtitle }}
        </p>
      </div>
    </div>

    <div v-if="badge" class="flex shrink-0 items-center">
      <span class="inline-flex items-center gap-1.5 rounded-xs border border-emerald-300 bg-emerald-50 px-2.5 py-1.5 text-xs font-medium text-emerald-700">
        <span class="font-mono size-1.5 bg-emerald-500"></span>
        {{ badge }}
      </span>
    </div>
  </header>
</template>
