<script setup>
import { RefreshCw, Search, Trash2 } from "lucide-vue-next";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  shownCount: {
    type: Number,
    default: 0,
  },
  totalCount: {
    type: Number,
    default: 0,
  },
  search: {
    type: String,
    default: "",
  },
  filter: {
    type: String,
    default: "all",
  },
  filterOptions: {
    type: Array,
    default: () => [],
  },
  loading: {
    type: Boolean,
    default: false,
  },
  clearing: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits([
  "update:search",
  "update:filter",
  "refresh",
  "request-clear",
]);
</script>

<template>
  <div
    class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
  >
    <div>
      <h2 class="text-sm font-semibold text-zinc-900">Activity records</h2>
      <p class="mt-1 text-xs text-zinc-500">
        {{ shownCount }} of {{ totalCount }} entries shown
      </p>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <div class="relative">
        <Search
          :size="14"
          class="absolute top-1/2 left-3 -translate-y-1/2 text-zinc-400"
        />
        <input
          :value="search"
          type="search"
          placeholder="Search file or path..."
          class="h-8 w-48 rounded-full border border-zinc-200 bg-zinc-50/70 pr-3 pl-8 text-xs text-zinc-700 outline-none transition focus:border-violet-400 focus:bg-white sm:w-56"
          @input="emit('update:search', $event.target.value)"
        />
      </div>

      <div
        role="tablist"
        aria-label="Filter history by operation"
        class="inline-flex items-center rounded-full border border-zinc-200 bg-zinc-100/90 p-0.5"
      >
        <button
          v-for="option in filterOptions"
          :key="option.value"
          type="button"
          role="tab"
          :aria-selected="filter === option.value"
          class="h-[26px] shrink-0 rounded-full px-3 text-[11px] font-medium transition-all"
          :class="
            filter === option.value
              ? 'bg-white text-violet-700 shadow-xs'
              : 'text-zinc-500 hover:text-zinc-800'
          "
          @click="emit('update:filter', option.value)"
        >
          {{ option.label }}
        </button>
      </div>

      <BaseButton
        variant="outline"
        size="sm"
        :disabled="loading"
        @click="emit('refresh')"
      >
        <template #icon>
          <RefreshCw :size="13" :class="loading ? 'animate-spin' : ''" />
        </template>
        Refresh
      </BaseButton>

      <BaseButton
        v-if="totalCount"
        variant="ghost"
        size="sm"
        :disabled="loading || clearing"
        @click="emit('request-clear')"
      >
        <template #icon>
          <Trash2 :size="13" />
        </template>
        Clear all
      </BaseButton>
    </div>
  </div>
</template>
