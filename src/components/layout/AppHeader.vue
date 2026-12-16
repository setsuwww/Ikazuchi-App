<script setup>
import { computed, ref, watch } from "vue";
import { useRouter } from "vue-router";
import { Search, Settings2, ChevronRight, X, PanelLeft } from "lucide-vue-next";

defineProps({
  title: {
    type: String,
    default: "Overview",
  },
});

const emit = defineEmits(["toggle-sidebar"]);

const router = useRouter();

const searchQuery = ref("");
const searchFocused = ref(false);

const searchablePages = [
  { label: "Overview", description: "Dashboard", path: "/overview" },
  { label: "Minify & Optimizer", description: "Optimize your files", path: "/optimizer" },
  { label: "Simplify", description: "Simplify your code", path: "/simplify" },
  { label: "Components", description: "Component library", path: "/components" },
  { label: "History", description: "Previous operations", path: "/history" },
  { label: "Settings", description: "Application preferences", path: "/settings" },
];

const searchResults = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();

  if (!query) return [];

  return searchablePages.filter((page) =>
    `${page.label} ${page.description} ${page.path}`
      .toLowerCase()
      .includes(query),
  );
});

function navigateTo(path) {
  router.push(path);
  searchQuery.value = "";
  searchFocused.value = false;
}

function handleSearchEnter() {
  if (searchResults.value.length) {
    navigateTo(searchResults.value[0].path);
  }
}

watch(searchQuery, (value) => {
  if (!value.trim()) searchFocused.value = false;
});
</script>

<template>
  <header
    class="relative z-20 flex h-16 shrink-0 items-center justify-between border-b border-zinc-200 bg-white px-5 sm:px-7"
  >
    <!-- Breadcrumb -->
    <div class="flex min-w-0 items-center gap-3">
      <button
        type="button"
        @click="emit('toggle-sidebar')"
        class="flex size-9 shrink-0 items-center justify-center rounded-full text-zinc-500 transition-colors hover:bg-zinc-100 hover:text-zinc-900"
        aria-label="Toggle sidebar"
        title="Toggle sidebar"
      >
        <PanelLeft v-once :size="17" />
      </button>

      <div class="flex min-w-0 items-center gap-2">
        <span
          v-once
          class="hidden text-[13px] font-medium text-zinc-400 sm:block"
        >
          Ikazuchi
        </span>

        <ChevronRight
          v-once
          :size="14"
          class="hidden shrink-0 text-zinc-300 sm:block"
        />

        <h1 class="truncate text-[13px] font-semibold text-zinc-900">
          {{ title }}
        </h1>
      </div>
    </div>

    <!-- Actions -->
    <div class="flex items-center gap-2 sm:gap-3">
      <!-- Search -->
      <div class="relative">
        <div
          class="flex h-9 w-9 items-center gap-2 rounded-full border border-zinc-100 bg-zinc-100 px-2.5 transition-all duration-200 focus-within:w-64 focus-within:border-violet-300 focus-within:bg-white sm:w-52.5 sm:focus-within:w-64"
        >
          <Search v-once :size="15" class="shrink-0 text-zinc-400" />

          <input
            v-model="searchQuery"
            type="text"
            placeholder="Search anything..."
            class="w-full min-w-0 bg-transparent text-xs text-zinc-700 outline-none placeholder:text-zinc-400"
            @focus="searchFocused = true"
            @keydown.enter.prevent="handleSearchEnter"
            @keydown.escape="searchQuery = ''; searchFocused = false"
          />

          <button
            v-show="searchQuery"
            type="button"
            class="shrink-0 text-zinc-400 hover:text-zinc-700"
            @click="searchQuery = ''; searchFocused = false"
            aria-label="Clear search"
          >
            <X v-once :size="14" />
          </button>
        </div>

        <!-- Search Results (v-show untuk dropdown yang sering dibuka/tutup) -->
        <div
          v-show="searchFocused && searchQuery.trim()"
          class="absolute right-0 top-12 z-50 w-64 overflow-hidden rounded-xl border border-zinc-200 bg-white p-1.5 shadow-lg"
        >
          <p
            v-once
            class="px-2.5 py-2 text-[10px] font-semibold uppercase tracking-wider text-zinc-400"
          >
            Search results
          </p>

          <button
            v-for="page in searchResults"
            :key="page.path"
            type="button"
            class="flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left transition-colors hover:bg-zinc-50"
            @click="navigateTo(page.path)"
          >
            <div>
              <p class="text-xs font-medium text-zinc-700">
                {{ page.label }}
              </p>
              <p class="mt-0.5 text-[10px] text-zinc-400">
                {{ page.description }}
              </p>
            </div>

            <ChevronRight :size="14" class="text-zinc-300" />
          </button>

          <p
            v-show="!searchResults.length"
            class="px-2.5 py-4 text-center text-xs text-zinc-400"
          >
            No pages found.
          </p>
        </div>
      </div>

      <div v-once class="hidden h-5 w-px bg-zinc-200 sm:block" />

      <!-- Settings -->
      <RouterLink
        to="/settings"
        aria-label="Settings"
        title="Settings"
        class="flex size-9 shrink-0 items-center justify-center rounded-full text-zinc-500 transition-colors hover:bg-zinc-100 hover:text-violet-600"
        active-class="bg-violet-50 text-violet-600"
      >
        <Settings2 v-once :size="18" />
      </RouterLink>
    </div>
  </header>
</template>
