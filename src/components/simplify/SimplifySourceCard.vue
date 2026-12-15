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
  <section class="rounded-lg border border-zinc-200 bg-white">
    <div class="border-b border-zinc-100 px-5 py-4">
      <div class="flex items-center justify-between gap-3">
        <div>
          <h2 class="text-sm font-semibold text-zinc-500">Source files</h2>
          <p class="mt-1 text-xs text-zinc-400">
            Drop JS/TS files or folders here, or browse your computer.
          </p>
        </div>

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
          class="flex h-10 w-10 items-center justify-center rounded-lg bg-zinc-200/60 text-zinc-600"
        >
          <Files :size="21" />
        </div>

        <p class="mt-3 text-sm font-medium text-zinc-500">
          Drag and drop files or folders
        </p>

        <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-400">
          Folders are scanned recursively. Supported JS/TS files are added to
          the queue and IDE workspace automatically.
        </p>

        <div class="mt-4 flex flex-wrap justify-center gap-2">
          <button
            type="button"
            :disabled="disabled || scanning"
            class="button-primary inline-flex h-9 items-center gap-2 px-3.5 text-xs font-medium rounded-full"
            @click="emit('browse-files')"
          >
            <Files :size="14" />
            Browse Files
          </button>

          <button
            type="button"
            :disabled="disabled || scanning"
            class="button-outline inline-flex h-9 items-center gap-2 px-3.5 text-xs font-medium rounded-full"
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
