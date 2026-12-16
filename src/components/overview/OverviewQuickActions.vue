<script setup>
import { ArrowUpRight, FileCode2, FolderOpen, ScanSearch } from "lucide-vue-next";
import { useRouter } from "vue-router";

const router = useRouter();

const quickActions = [
  {
    title: "Start optimizing",
    description: "Minify and simplify your code.",
    icon: ScanSearch,
    to: "/optimizer",
  },
  {
    title: "Open a project",
    description: "Browse files from your local machine.",
    icon: FolderOpen,
    to: "/files",
  },
  {
    title: "Explore features",
    description: "Discover available optimization tools.",
    icon: FileCode2,
    to: "/optimizer",
  },
];
</script>

<template>
  <div v-once class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
    <button
      v-for="action in quickActions"
      :key="action.title"
      type="button"
      class="group flex min-h-37.5 flex-col items-start border border-zinc-200 bg-white p-5 text-left transition-colors hover:border-violet-300"
      @click="router.push(action.to)"
    >
      <div class="flex w-full items-center justify-between">
        <div
          class="flex size-9 items-center justify-center rounded-md bg-violet-50 text-violet-600"
        >
          <component :is="action.icon" :size="19" />
        </div>

        <ArrowUpRight
          :size="17"
          class="text-zinc-300 transition-colors group-hover:text-violet-600"
        />
      </div>

      <h3 class="mt-6 text-sm font-semibold text-zinc-900">
        {{ action.title }}
      </h3>

      <p class="mt-1 text-xs leading-5 text-zinc-500">
        {{ action.description }}
      </p>
    </button>
  </div>
</template>
