<script setup>
import { Files, FolderOpen, LoaderCircle, Trash2 } from "lucide-vue-next";

defineProps({
  totalFiles: { type: Number, default: 0 },
  scanning: { type: Boolean, default: false },
  hasFiles: { type: Boolean, default: false },
});

const emit = defineEmits(["browse-files", "browse-folder", "clear"]);
</script>

<template>
  <section class="rounded-lg border border-zinc-200 bg-white">
    <div class="flex items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4">
      <div v-once>
        <h2 class="text-sm font-semibold text-zinc-500">Source files</h2>
        <p class="mt-1 text-xs text-zinc-400">
          Drop files or folders here, or browse your computer to check line counts.
        </p>
      </div>

      <div class="flex items-center gap-3">
        <button
          v-if="hasFiles"
          type="button"
          :disabled="scanning"
          class="inline-flex items-center gap-1.5 text-xs font-medium text-zinc-500 transition hover:text-red-600 disabled:opacity-40"
          @click="emit('clear')"
        >
          <Trash2 :size="13" />
          Clear all
        </button>

        <span
          class="rounded-full border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600"
        >
          {{ totalFiles }} files
        </span>
      </div>
    </div>

    <div class="p-5">
      <div
        class="flex min-h-44 flex-col items-center justify-center rounded-xs border border-dashed border-zinc-300 bg-zinc-50/70 px-5 py-8 text-center"
      >
        <div
          v-once
          class="flex h-10 w-10 items-center justify-center rounded-lg bg-zinc-200/60 text-zinc-600"
        >
          <Files :size="21" />
        </div>

        <p v-once class="mt-3 text-sm font-medium text-zinc-500">
          Drag and drop files or folders
        </p>

        <p v-once class="mt-1 max-w-sm text-xs leading-5 text-zinc-400">
          Folders are scanned recursively. Files exceeding your configured line
          threshold will be flagged for component separation.
        </p>

        <div class="mt-4 flex flex-wrap justify-center gap-2">
          <button
            type="button"
            :disabled="scanning"
            class="button-primary inline-flex h-9 items-center gap-2 rounded-full px-3.5 text-xs font-medium disabled:cursor-not-allowed disabled:opacity-50"
            @click="emit('browse-files')"
          >
            <Files :size="14" />
            Scan Files
          </button>

          <button
            type="button"
            :disabled="scanning"
            class="button-outline inline-flex h-9 items-center gap-2 rounded-full px-3.5 text-xs font-medium disabled:cursor-not-allowed disabled:opacity-50"
            @click="emit('browse-folder')"
          >
            <FolderOpen :size="14" />
            Scan Folder
          </button>
        </div>

        <div
          v-show="scanning"
          class="mt-4 flex items-center gap-2 text-xs text-zinc-500"
        >
          <LoaderCircle :size="14" class="animate-spin" />
          Scanning folder...
        </div>
      </div>
    </div>
  </section>
</template>
