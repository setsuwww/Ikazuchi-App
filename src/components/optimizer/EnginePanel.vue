<script setup>
import { Zap } from "lucide-vue-next";

const formats = [
  "HTML",
  "CSS",
  "JavaScript",
  "TypeScript",
  "JSON",
  "Vue",
  "Astro",
  "Svelte",
];
</script>

<template>
  <section v-once class="rounded-lg border border-zinc-200 bg-white p-5">
    <div class="flex items-center gap-2">
      <Zap :size="16" class="text-violet-600" />
      <h2 class="text-sm font-semibold text-zinc-900">
        Optimization engine
      </h2>
    </div>

    <p class="mt-2 text-xs leading-5 text-zinc-500">
      Ikazuchi automatically detects the source format and uses the
      appropriate Rust optimization engine.
    </p>

    <div class="mt-4 divide-y divide-zinc-100">
      <div
        v-for="format in formats"
        :key="format"
        class="flex items-center justify-between py-2"
      >
        <span class="text-xs text-zinc-600">{{ format }}</span>
        <span class="text-xs font-medium text-emerald-600">
          Available
        </span>
      </div>
    </div>
  </section>
</template>
