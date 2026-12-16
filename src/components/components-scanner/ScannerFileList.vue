<script setup>
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { Search, FileSearch } from "lucide-vue-next";
import ScannerFileRow from "./ScannerFileRow.vue";
import { debounce } from "../../lib/utils/timing";

const props = defineProps({
  files: { type: Array, default: () => [] },
  threshold: { type: Number, required: true },
});

const emit = defineEmits(["remove"]);

const search = ref("");
const debouncedQuery = ref("");
const filter = ref("all");

const filterOptions = [
  { value: "all", label: "All" },
  { value: "warning", label: "Needs review" },
  { value: "safe", label: "Within limit" },
  { value: "failed", label: "Failed" },
];

// Debounce pencarian agar daftar file besar tidak difilter ulang di setiap keystroke
const updateSearchQuery = debounce((value) => {
  debouncedQuery.value = value.trim().toLowerCase();
}, 150);

watch(search, (value) => {
  if (!value.trim()) {
    updateSearchQuery.cancel();
    debouncedQuery.value = "";
    return;
  }
  updateSearchQuery(value);
});

const filteredFiles = computed(() => {
  const query = debouncedQuery.value;

  return props.files.filter((file) => {
    const matchesSearch =
      !query ||
      file.name.toLowerCase().includes(query) ||
      file.path.toLowerCase().includes(query);

    const matchesFilter =
      filter.value === "all" || file.status === filter.value;

    return matchesSearch && matchesFilter;
  });
});

onBeforeUnmount(() => {
  updateSearchQuery.cancel();
});
</script>

<template>
  <section class="overflow-hidden rounded-lg border border-zinc-200 bg-white">
    <div
      class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
    >
      <div>
        <h2 v-once class="text-sm font-semibold text-zinc-900">
          Scanned files
        </h2>
        <p class="mt-1 text-xs text-zinc-500">
          {{ filteredFiles.length }} of {{ files.length }} files shown
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <div class="relative">
          <Search
            v-once
            :size="14"
            class="absolute top-1/2 left-3 -translate-y-1/2 text-zinc-400"
          />
          <input
            v-model="search"
            type="search"
            placeholder="Search files..."
            class="h-8 w-48 rounded-full border border-zinc-200 bg-zinc-50/70 pr-3 pl-8 text-xs text-zinc-700 outline-none transition focus:border-violet-400 focus:bg-white"
          />
        </div>

        <div
          role="tablist"
          aria-label="Filter scanned files"
          class="inline-flex max-w-full items-center overflow-x-auto rounded-full border border-zinc-200 bg-zinc-100/90 p-0.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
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
            @click="filter = option.value"
          >
            {{ option.label }}
          </button>
        </div>
      </div>
    </div>

    <div
      v-if="filteredFiles.length"
      class="max-h-[460px] divide-y divide-zinc-100 overflow-y-auto"
    >
      <ScannerFileRow
        v-for="file in filteredFiles"
        :key="file.id"
        v-memo="[file.id, file.status, file.lineCount, threshold]"
        :file="file"
        :threshold="threshold"
        @remove="emit('remove', $event)"
      />
    </div>

    <div
      v-else
      class="flex min-h-48 flex-col items-center justify-center px-6 text-center"
    >
      <FileSearch v-once :size="24" class="text-zinc-300" />
      <p v-once class="mt-3 text-xs font-medium text-zinc-600">
        No matching files
      </p>
      <p v-once class="mt-1 text-xs text-zinc-400">
        Try another search keyword or change the selected filter.
      </p>
    </div>
  </section>
</template>
