<script setup>
import { Files, FolderOpen, LoaderCircle } from "lucide-vue-next";

defineProps({
  totalFiles: {
    type: Number,
    default: 0,
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  scanning: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["browse-files", "browse-folder"]);
</script>

<template>
  <section class="rounded-xs border border-zinc-200 bg-white">
    <div class="border-b border-zinc-100 px-5 py-4">
      <div class="flex items-center justify-between gap-3">
        <div>
          <h2 class="text-sm font-semibold text-zinc-900">Source files</h2>
          <p class="mt-1 text-xs text-zinc-500">
            Drop JS/TS files or folders here, or browse your computer.
          </p>
        </div>

        <span
          class="rounded-xs border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600"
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
          class="flex h-11 w-11 items-center justify-center rounded-xs border border-zinc-200 bg-white text-zinc-600"
        >
          <Files :size="21" />
        </div>

        <p class="mt-3 text-sm font-medium text-zinc-800">
          Drag and drop files or folders
        </p>

        <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-500">
          Folders are scanned recursively. Supported JS/TS files are added to
          the queue and IDE workspace automatically.
        </p>

        <div class="mt-4 flex flex-wrap justify-center gap-2">
          <button
            type="button"
            :disabled="disabled || scanning"
            class="inline-flex h-9 items-center gap-2 rounded-xs bg-violet-700 px-3.5 text-xs font-medium text-white transition hover:bg-violet-900 disabled:cursor-not-allowed disabled:opacity-50"
            @click="emit('browse-files')"
          >
            <Files :size="14" />
            Browse Files
          </button>

          <button
            type="button"
            :disabled="disabled || scanning"
            class="inline-flex h-9 items-center gap-2 rounded-xs border border-zinc-300 bg-white px-3.5 text-xs font-medium text-zinc-700 transition hover:bg-zinc-50 disabled:cursor-not-allowed disabled:opacity-50"
            @click="emit('browse-folder')"
          >
            <FolderOpen :size="14" />
            Browse Folder
          </button>
        </div>

        <div
          v-if="scanning"
          class="mt-4 flex items-center gap-2 text-xs text-zinc-500"
        >
          <LoaderCircle :size="14" class="animate-spin" />
          Scanning folder...
        </div>
      </div>
    </div>
  </section>
</template>
