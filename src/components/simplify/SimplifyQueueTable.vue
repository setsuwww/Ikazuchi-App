<script setup>
import {
  CheckCircle2,
  CircleAlert,
  Files,
  FileText,
  LoaderCircle,
  Trash2,
  X,
} from "lucide-vue-next";
import { formatFileSize } from "../../lib/utils/format";

defineProps({
  files: {
    type: Array,
    default: () => [],
  },
  activeId: {
    type: String,
    default: "",
  },
  disabled: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["select", "remove", "clear"]);

function getSavedPercent(file) {
  if (!file.originalSize || !file.simplifiedSize) return 0;
  return (((file.originalSize - file.simplifiedSize) / file.originalSize) * 100).toFixed(1);
}
</script>

<template>
  <section class="overflow-hidden rounded-lg border border-zinc-200 bg-white">
    <div
      class="flex items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
    >
      <div>
        <h2 v-once class="text-sm font-semibold text-zinc-500">
          Processing queue
        </h2>
        <p class="mt-1 text-xs text-zinc-400">
          {{ files.length }} source files selected · Click a row to inspect in IDE
        </p>
      </div>

      <button
        v-if="files.length"
        type="button"
        :disabled="disabled"
        class="inline-flex items-center gap-1.5 text-xs font-medium text-zinc-500 transition hover:text-red-600 disabled:opacity-40"
        @click="emit('clear')"
      >
        <Trash2 :size="13" />
        Clear all
      </button>
    </div>

    <div v-if="files.length" class="max-h-80 overflow-auto">
      <table class="w-full border-collapse text-left">
        <thead
          v-once
          class="sticky top-0 z-10 border-b border-zinc-100 bg-zinc-50 text-[11px] font-medium uppercase tracking-wide text-zinc-500"
        >
          <tr>
            <th class="px-5 py-2.5">File</th>
            <th class="px-3 py-2.5">Type</th>
            <th class="px-3 py-2.5">Status</th>
            <th class="px-3 py-2.5 text-right">Size</th>
            <th class="w-12 px-4 py-2.5 text-right"></th>
          </tr>
        </thead>

        <tbody class="divide-y divide-zinc-100">
          <tr
            v-for="file in files"
            :key="file.id"
            v-memo="[
              file.id === activeId,
              file.name,
              file.extension,
              file.status,
              file.simplifiedSize,
              file.originalSize,
              file.error,
              disabled,
            ]"
            class="cursor-pointer transition-colors hover:bg-zinc-50/80"
            :class="file.id === activeId ? 'bg-violet-50/50' : ''"
            @click="emit('select', file.id)"
          >
            <td class="max-w-xs px-5 py-3 sm:max-w-md">
              <div class="flex items-center gap-3">
                <div
                  class="flex h-8 w-8 shrink-0 items-center justify-center rounded-xs border border-amber-100 bg-amber-50 text-amber-500"
                >
                  <FileText :size="15" />
                </div>

                <div class="min-w-0">
                  <p class="truncate text-xs font-medium text-zinc-800">
                    {{ file.name }}
                  </p>
                  <p class="mt-0.5 truncate text-[11px] text-zinc-400">
                    {{ file.path }}
                  </p>
                </div>
              </div>
            </td>

            <td class="px-3 py-3">
              <span
                class="rounded-full bg-zinc-100 px-2 py-0.5 text-[10px] font-medium uppercase text-zinc-500"
              >
                {{ file.extension || "FILE" }}
              </span>
            </td>

            <td class="px-3 py-3">
              <span
                v-if="file.status === 'simplifying'"
                class="inline-flex items-center gap-1.5 text-[11px] font-medium text-violet-600"
              >
                <LoaderCircle :size="13" class="animate-spin" />
                Simplifying
              </span>

              <span
                v-else-if="file.status === 'simplified'"
                class="inline-flex items-center gap-1.5 text-[11px] font-medium text-emerald-600"
              >
                <CheckCircle2 :size="13" />
                Simplified
              </span>

              <span
                v-else-if="file.status === 'applied'"
                class="inline-flex items-center gap-1.5 text-[11px] font-medium text-violet-700"
              >
                <CheckCircle2 :size="13" />
                Applied
              </span>

              <span
                v-else-if="file.status === 'error'"
                class="inline-flex items-center gap-1.5 text-[11px] font-medium text-red-600"
                :title="file.error"
              >
                <CircleAlert :size="13" />
                Failed
              </span>

              <span v-else class="text-[11px] text-zinc-400">Pending</span>
            </td>

            <td class="px-3 py-3 text-right tabular-nums">
              <p class="text-xs text-zinc-700">
                {{ formatFileSize(file.originalSize) }}
              </p>
              <p
                v-if="file.simplifiedSize > 0"
                class="mt-0.5 text-[11px] text-emerald-600"
              >
                {{ formatFileSize(file.simplifiedSize) }} (-{{
                  getSavedPercent(file)
                }}%)
              </p>
            </td>

            <td class="px-4 py-3 text-right">
              <button
                type="button"
                :disabled="disabled"
                class="inline-flex h-6 w-6 items-center justify-center rounded-full text-zinc-400 transition hover:bg-red-500 hover:text-red-50 disabled:opacity-30"
                aria-label="Remove file"
                @click.stop="emit('remove', file)"
              >
                <X :size="14" />
              </button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-else class="px-5 py-10 text-center">
      <Files :size="22" class="mx-auto text-zinc-300" />
      <p class="mt-3 text-xs font-medium text-zinc-400">No files in queue</p>
      <p class="mt-1 text-xs text-zinc-400">
        Select files or drop a folder above to get started.
      </p>
    </div>
  </section>
</template>
