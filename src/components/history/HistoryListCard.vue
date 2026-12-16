<script setup>
import { History, LoaderCircle } from "lucide-vue-next";
import BaseCard from "../ui/BaseCard.vue";
import BaseEmptyState from "../ui/BaseEmptyState.vue";
import HistoryToolbar from "./HistoryToolbar.vue";
import HistoryEntryCard from "./HistoryEntryCard.vue";

defineProps({
  items: {
    type: Array,
    default: () => [],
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
  deletingId: {
    type: String,
    default: "",
  },
});

const emit = defineEmits([
  "update:search",
  "update:filter",
  "refresh",
  "request-clear",
  "delete",
]);
</script>

<template>
  <BaseCard overflow-hidden>
    <HistoryToolbar
      :shown-count="items.length"
      :total-count="totalCount"
      :search="search"
      :filter="filter"
      :filter-options="filterOptions"
      :loading="loading"
      :clearing="clearing"
      @update:search="emit('update:search', $event)"
      @update:filter="emit('update:filter', $event)"
      @refresh="emit('refresh')"
      @request-clear="emit('request-clear')"
    />

    <div
      v-if="loading && !totalCount"
      class="flex min-h-60 items-center justify-center gap-2 text-xs text-zinc-500"
    >
      <LoaderCircle :size="16" class="animate-spin text-violet-600" />
      Loading history...
    </div>

    <div v-else-if="items.length" class="divide-y divide-zinc-100">
      <HistoryEntryCard
        v-for="item in items"
        :key="item.id"
        v-memo="[item.id, deletingId === item.id]"
        :item="item"
        :deleting="deletingId === item.id"
        @delete="emit('delete', $event)"
      />
    </div>

    <BaseEmptyState
      v-else
      :icon="History"
      :title="
        totalCount ? 'No matching history entries' : 'No history recorded yet'
      "
      :description="
        totalCount
          ? 'Try changing your search keyword or operation filter.'
          : 'Your completed optimization and simplification records will appear here.'
      "
      min-height="lg"
    />
  </BaseCard>
</template>
