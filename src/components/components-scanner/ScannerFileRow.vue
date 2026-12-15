<script setup>
import { computed } from "vue";
import { AlertTriangle, CheckCircle2, XCircle, X } from "lucide-vue-next";

const props = defineProps({
  file: { type: Object, required: true },
  threshold: { type: Number, required: true },
});

const emit = defineEmits(["remove"]);

const excessLines = computed(() =>
  Math.max(0, (props.file.lineCount || 0) - props.threshold),
);
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-4 px-5 py-3.5">
    <div class="flex min-w-0 flex-1 items-start gap-3">
      <div
        class="mt-0.5 flex h-9 w-9 shrink-0 items-center justify-center rounded-lg"
        :class="{
          'bg-amber-50 text-amber-600': file.status === 'warning',
          'bg-emerald-50 text-emerald-600': file.status === 'safe',
          'bg-red-50 text-red-600': file.status === 'failed',
        }"
      >
        <AlertTriangle v-if="file.status === 'warning'" :size="16" />
        <CheckCircle2 v-else-if="file.status === 'safe'" :size="16" />
        <XCircle v-else :size="16" />
      </div>

      <div class="min-w-0 flex-1">
        <div class="flex flex-wrap items-center gap-2">
          <p class="truncate text-xs font-medium text-zinc-800">
            {{ file.name }}
          </p>

          <span
            v-if="file.status === 'warning'"
            class="rounded-full border border-amber-200 bg-amber-50 px-2 py-0.5 text-[10px] font-medium text-amber-700"
          >
            +{{ excessLines.toLocaleString("en-US") }} over limit
          </span>
        </div>

        <p class="mt-0.5 truncate text-[11px] text-zinc-400" :title="file.path">
          {{ file.path }}
        </p>

        <p v-if="file.error" class="mt-1.5 text-[11px] text-red-600">
          {{ file.error }}
        </p>

        <p
          v-else-if="file.status === 'warning'"
          class="mt-1.5 text-[11px] text-amber-700"
        >
          Exceeds {{ threshold.toLocaleString("en-US") }} lines. Consider
          splitting into smaller components.
        </p>

        <p v-else class="mt-1.5 text-[11px] text-emerald-700">
          Within the configured line threshold.
        </p>
      </div>
    </div>

    <div class="flex shrink-0 items-center gap-3">
      <div class="text-right">
        <p class="font-mono text-xs font-semibold tabular-nums text-zinc-800">
          {{ file.lineCount.toLocaleString("en-US") }}
          <span class="font-sans text-[11px] font-normal text-zinc-400">
            lines
          </span>
        </p>
      </div>

      <span
        class="shrink-0 rounded-full bg-zinc-100 px-2 py-1 text-[10px] font-medium uppercase text-zinc-500"
      >
        {{ file.extension || "FILE" }}
      </span>

      <button
        type="button"
        class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-red-500 hover:text-red-50"
        aria-label="Remove file"
        title="Remove file"
        @click="emit('remove', file.path)"
      >
        <X :size="14" />
      </button>
    </div>
  </div>
</template>
