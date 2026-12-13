
<script setup>
import {
  ArrowUpRight,
  FileCode2,
  FolderOpen,
  ScanSearch,
} from "lucide-vue-next";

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
  <section class="mx-auto w-full max-w-[1400px] space-y-8 p-8">
    <div class="space-y-2">
      <p class="text-xs font-semibold uppercase tracking-[0.15em] text-violet-600">
        Workspace
      </p>

      <h2 class="text-2xl font-semibold tracking-tight text-zinc-900">
        Welcome to Ikazuchi.
      </h2>

      <p class="max-w-xl text-sm leading-6 text-zinc-500">
        Your local code optimization studio. Analyze, simplify,
        and optimize your code directly on your machine.
      </p>
    </div>

    <div class="grid gap-4 md:grid-cols-2 xl:grid-cols-3">
      <button
        v-for="action in quickActions"
        :key="action.title"
        @click="router.push(action.to)"
        class="group flex min-h-[150px] flex-col items-start border border-zinc-200 bg-white p-5 text-left transition-colors hover:border-violet-300"
      >
        <div class="flex w-full items-center justify-between">
          <div class="flex size-9 items-center justify-center rounded-md bg-violet-50 text-violet-600">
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

    <section class="space-y-4">
      <div class="flex items-center justify-between">
        <h3 class="text-sm font-semibold text-zinc-900">
          Recent activity
        </h3>

        <span class="text-xs text-zinc-400">
          Your latest operations
        </span>
      </div>

      <div class="flex min-h-[190px] flex-col items-center justify-center border border-dashed border-zinc-300 bg-white px-6 text-center">
        <div class="flex size-10 items-center justify-center rounded-full bg-zinc-100 text-zinc-400">
          <FileCode2 :size="19" />
        </div>

        <p class="mt-3 text-sm font-medium text-zinc-700">
          Nothing here yet
        </p>

        <p class="mt-1 text-xs text-zinc-400">
          Your optimization history will appear here.
        </p>
      </div>
    </section>
  </section>
</template>
