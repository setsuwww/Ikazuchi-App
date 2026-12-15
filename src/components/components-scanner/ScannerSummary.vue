<script setup>
import {
  Files,
  AlertTriangle,
  CheckCircle2,
  List,
  CircleAlert,
} from "lucide-vue-next";

defineProps({
  total: { type: Number, default: 0 },
  warnings: { type: Number, default: 0 },
  safe: { type: Number, default: 0 },
  failed: { type: Number, default: 0 },
  lines: { type: Number, default: 0 },
  threshold: { type: Number, required: true },
});
</script>

<template>
  <section class="space-y-4">
    <div>
      <h2 class="text-sm font-semibold text-zinc-900">Analysis summary</h2>
      <p class="mt-1 text-xs text-zinc-500">
        Files above {{ threshold.toLocaleString("en-US") }} lines trigger a component split warning.
      </p>
    </div>

    <div class="grid grid-cols-2 gap-3 xl:grid-cols-4">
      <div class="rounded-lg border border-zinc-200 bg-white p-4">
        <div class="flex items-center justify-between text-zinc-500">
          <span class="text-xs">Total files</span>
          <Files :size="15" class="text-zinc-400" />
        </div>
        <p class="mt-3 font-mono text-2xl font-semibold tabular-nums text-zinc-900">
          {{ total }}
        </p>
      </div>

      <div
        class="rounded-lg border p-4"
        :class="
          warnings > 0
            ? 'border-amber-200 bg-amber-50/70'
            : 'border-zinc-200 bg-white'
        "
      >
        <div class="flex items-center justify-between text-amber-700">
          <span class="text-xs font-medium">Needs review</span>
          <AlertTriangle :size="15" class="text-amber-600" />
        </div>
        <p class="mt-3 font-mono text-2xl font-semibold tabular-nums text-amber-700">
          {{ warnings }}
        </p>
      </div>

      <div class="rounded-lg border border-zinc-200 bg-white p-4">
        <div class="flex items-center justify-between text-emerald-700">
          <span class="text-xs font-medium">Within limit</span>
          <CheckCircle2 :size="15" class="text-emerald-600" />
        </div>
        <p class="mt-3 font-mono text-2xl font-semibold tabular-nums text-zinc-900">
          {{ safe }}
        </p>
      </div>

      <div class="rounded-lg border border-zinc-200 bg-white p-4">
        <div class="flex items-center justify-between text-zinc-500">
          <span class="text-xs">Total lines</span>
          <List :size="15" class="text-zinc-400" />
        </div>
        <p class="mt-3 font-mono text-2xl font-semibold tabular-nums text-zinc-900">
          {{ lines.toLocaleString("en-US") }}
        </p>
      </div>
    </div>

    <div
      v-if="failed"
      class="flex items-center gap-2 rounded-lg border border-red-200 bg-red-50 px-4 py-2.5 text-xs text-red-700"
    >
      <CircleAlert :size="14" class="shrink-0 text-red-600" />
      <span>{{ failed }} file(s) could not be read.</span>
    </div>
  </section>
</template>
