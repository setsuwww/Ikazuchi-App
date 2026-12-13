<script setup>
import {
  Search,
  Settings2,
  ChevronRight,
} from "lucide-vue-next";

defineProps({
  title: {
    type: String,
    default: "Overview",
  },
});
</script>

<template>
  <header
    class="flex h-16 shrink-0 items-center justify-between border-b border-zinc-200 bg-white px-7"
  >
    <!-- Breadcrumb -->
    <div class="flex items-center gap-2">
      <span class="text-[13px] font-medium text-zinc-400">
        Ikazuchi
      </span>

      <ChevronRight :size="14" class="text-zinc-300" />

      <h1 class="text-[13px] font-semibold text-zinc-900">
        {{ title }}
      </h1>
    </div>

    <!-- Actions -->
    <div class="flex items-center gap-3">
      <button
        class="flex h-9 w-[210px] items-center gap-2 rounded-md border border-zinc-200 bg-zinc-50 px-3 text-left transition-colors hover:border-zinc-300 hover:bg-white"
      >
        <Search :size="15" class="text-zinc-400" />

        <span class="flex-1 text-xs text-zinc-400">
          Search anything...
        </span>

        <kbd
          class="rounded border border-zinc-200 bg-white px-1.5 py-0.5 text-[10px] text-zinc-400"
        >
          ⌘ K
        </kbd>
      </button>

      <div class="h-5 w-px bg-zinc-200" />

      <button
        class="flex size-9 items-center justify-center rounded-md text-zinc-500 transition-colors hover:bg-zinc-100 hover:text-zinc-900"
        aria-label="Settings"
        title="Settings"
      >
        <Settings2 :size="18" />
      </button>
    </div>
  </header>
</template>
