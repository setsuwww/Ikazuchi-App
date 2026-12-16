<script setup>
import { Files, FolderOpen, LoaderCircle } from "lucide-vue-next";
import BaseCard from "../ui/BaseCard.vue";
import BaseButton from "../ui/BaseButton.vue";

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
  title: {
    type: String,
    default: "Source files",
  },
  subtitle: {
    type: String,
    default: "Drop files or folders here, or browse your computer.",
  },
  dropDescription: {
    type: String,
    default:
      "Folders are scanned recursively. Supported source files are added to the processing queue.",
  },
});

const emit = defineEmits(["browse-files", "browse-folder"]);
</script>

<template>
  <BaseCard>
    <template #header>
      <div>
        <h2 class="text-sm font-semibold text-zinc-500">{{ title }}</h2>
        <p class="mt-1 text-xs text-zinc-400">{{ subtitle }}</p>
      </div>
    </template>

    <template #header-right>
      <span
        class="rounded-full border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600"
      >
        {{ totalFiles }} files
      </span>
    </template>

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

        <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-400">
          {{ dropDescription }}
        </p>

        <div class="mt-4 flex flex-wrap justify-center gap-2">
          <BaseButton
            variant="primary"
            :disabled="disabled || scanning"
            @click="emit('browse-files')"
          >
            <template #icon>
              <Files :size="14" />
            </template>
            Browse Files
          </BaseButton>

          <BaseButton
            variant="outline"
            :disabled="disabled || scanning"
            @click="emit('browse-folder')"
          >
            <template #icon>
              <FolderOpen :size="14" />
            </template>
            Browse Folder
          </BaseButton>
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
  </BaseCard>
</template>
