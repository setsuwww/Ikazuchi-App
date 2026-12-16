<script setup>
import { Files, FileText, Trash2, X } from "lucide-vue-next";
import BaseCard from "../ui/BaseCard.vue";
import BaseButton from "../ui/BaseButton.vue";
import BaseBadge from "../ui/BaseBadge.vue";
import BaseEmptyState from "../ui/BaseEmptyState.vue";
import { getFileExtension, getFileName } from "../../lib/utils/format";

defineProps({
  files: {
    type: Array,
    default: () => [],
  },
  disabled: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["remove", "clear"]);
</script>

<template>
  <BaseCard overflow-hidden>
    <template #header>
      <div>
        <h2 v-once class="text-sm font-semibold text-zinc-500">
          Processing queue
        </h2>
        <p class="mt-1 text-xs text-zinc-400">
          {{ files.length }} source files selected
        </p>
      </div>
    </template>

    <template #header-right>
      <BaseButton
        v-if="files.length"
        variant="ghost"
        size="xs"
        :disabled="disabled"
        @click="emit('clear')"
      >
        <template #icon>
          <Trash2 :size="13" />
        </template>
        Clear all
      </BaseButton>
    </template>

    <div
      v-if="files.length"
      class="max-h-80 divide-y divide-zinc-100 overflow-y-auto"
    >
      <div
        v-for="file in files"
        :key="file"
        v-memo="[file, disabled]"
        class="flex items-center gap-3 px-5 py-3"
      >
        <div
          class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-amber-50 text-amber-500"
        >
          <FileText :size="16" />
        </div>

        <div class="min-w-0 flex-1">
          <p class="truncate text-xs font-medium text-zinc-700">
            {{ getFileName(file) }}
          </p>
          <p class="mt-1 truncate text-[11px] text-zinc-400">
            {{ file }}
          </p>
        </div>

        <BaseBadge uppercase>
          {{ getFileExtension(file) || "FILE" }}
        </BaseBadge>

        <button
          type="button"
          :disabled="disabled"
          class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-red-500 hover:text-red-50 disabled:opacity-30"
          aria-label="Remove file"
          @click="emit('remove', file)"
        >
          <X :size="14" />
        </button>
      </div>
    </div>

    <BaseEmptyState
      v-else
      :icon="Files"
      title="No files in queue"
      description="Select files or drop a folder to get started."
      min-height="sm"
    />
  </BaseCard>
</template>
