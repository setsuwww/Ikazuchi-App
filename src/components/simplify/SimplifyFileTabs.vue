<script setup>
import { X, FileCode2 } from "lucide-vue-next";

defineProps({
  files: {
    type: Array,
    default: () => [],
  },
  activeId: {
    type: String,
    default: "",
  },
});

const emit = defineEmits(["select", "remove"]);
</script>

<template>
  <div class="flex min-w-0 items-center border-b border-zinc-200 bg-zinc-50">
    <div class="flex min-w-0 flex-1 overflow-x-auto scrollbar-thin">
      <button
        v-for="file in files"
        :key="file.id"
        type="button"
        class="group flex shrink-0 items-center gap-2 border-r border-zinc-200 px-3 py-2.5 text-xs transition-colors"
        :class="
          activeId === file.id
            ? 'border-b-2 border-b-violet-600 bg-white font-medium text-violet-700'
            : 'text-zinc-500 hover:bg-zinc-100 hover:text-zinc-800'
        "
        @click="emit('select', file.id)"
      >
        <FileCode2 :size="14" />

        <span class="max-w-40 truncate">
          {{ file.name }}
        </span>

        <span class="text-[10px] text-zinc-400">
          {{ file.extension.toUpperCase() }}
        </span>

        <span
          role="button"
          tabindex="0"
          class="ml-1 flex size-4 items-center justify-center rounded-sm text-zinc-400 hover:bg-zinc-200 hover:text-zinc-800"
          @click.stop="emit('remove', file.id)"
          @keydown.enter.stop="emit('remove', file.id)"
        >
          <X :size="12" />
        </span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.scrollbar-thin {
  scrollbar-width: thin;
  scrollbar-color: #d4d4d8 transparent;
}
</style>
