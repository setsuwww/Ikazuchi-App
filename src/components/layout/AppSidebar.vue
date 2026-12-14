
<script setup>
import {
  Zap,
  LayoutDashboard,
  ScanSearch,
  Minimize2,
  FolderOpen,
  History,
  Settings2,
  ChevronLeft,
  Command,
} from "lucide-vue-next";

import { RouterLink } from "vue-router";

const navigation = [
  {
    label: "WORKSPACE",
    items: [
      {
        id: "overview",
        label: "Overview",
        icon: LayoutDashboard,
        to: "/overview",
      },
      {
        id: "optimizer",
        label: "Optimizer",
        icon: ScanSearch,
        to: "/optimizer",
      },
      {
        id: "minify",
        label: "Minify",
        icon: Minimize2,
        to: "/minify",
      },
      {
        id: "files",
        label: "File Manager",
        icon: FolderOpen,
        to: "/files",
      },
    ],
  },
  {
    label: "ACTIVITY",
    items: [
      {
        id: "history",
        label: "History",
        icon: History,
        to: "/history",
      },
    ],
  },
];
</script>


<template>
  <aside class="flex h-screen w-[248px] shrink-0 flex-col border-r border-zinc-200 bg-white">
    <!-- Brand -->
    <div class="flex h-16 items-center gap-3 border-b border-zinc-200 px-5">
      <div class="flex size-10 items-center justify-center">
        <img src="/icon.png" />
      </div>

      <div class="flex flex-col leading-none">
        <span class="text-[15px] tracking-tight font-semibold text-transparent bg-clip-text bg-linear-to-r from-violet-600 via-purple-500 to-violet-600">
          Ikazuchi.
        </span>

        <span class="mt-1 text-[10px] font-medium tracking-wide text-zinc-400">
          DESKTOP STUDIO
        </span>
      </div>

      <button
        class="ml-auto flex size-7 items-center justify-center rounded-md text-zinc-400 transition-colors hover:bg-zinc-100 hover:text-zinc-700"
        aria-label="Collapse sidebar"
        title="Collapse sidebar"
      >
        <ChevronLeft :size="16" />
      </button>
    </div>

    <!-- Navigation -->
    <nav class="flex-1 space-y-7 overflow-y-auto px-3 py-6">
      <section
        v-for="group in navigation"
        :key="group.label"
        class="space-y-2"
      >
        <h2 class="px-3 text-[10px] font-semibold tracking-[0.13em] text-zinc-400">
          {{ group.label }}
        </h2>

        <div class="space-y-1">
          <RouterLink
            v-for="item in group.items"
            :key="item.id"
            :to="item.to"
            :aria-label="item.label"
            :class="[
              'group flex h-10 items-center gap-3 rounded-md px-3 text-[13px] transition-colors duration-150',
              $route.path === item.to
                ? 'bg-violet-50 font-semibold text-violet-700'
                : 'font-medium text-zinc-500 hover:bg-zinc-50 hover:text-zinc-900',
            ]"
          >
            <component
              :is="item.icon"
              :size="17"
              :stroke-width="$route.path === item.to ? 2.2 : 1.8"
              class="shrink-0"
            />

            <span>{{ item.label }}</span>

            <span
              v-if="$route.path === item.to"
              class="ml-auto size-1.5 rounded-full bg-violet-600"
            />
          </RouterLink>
        </div>
      </section>
    </nav>

    <!-- Bottom -->
    <div class="space-y-3 border-t border-zinc-100 p-3">
      <RouterLink
        to="/settings"
        :class="[
          'flex h-10 items-center gap-3 rounded-md px-3 text-[13px] transition-colors',
          $route.path === '/settings'
            ? 'bg-violet-50 font-semibold text-violet-700'
            : 'font-medium text-zinc-500 hover:bg-zinc-50 hover:text-zinc-900',
        ]"
      >
        <Settings2 :size="17" />
        Settings
      </RouterLink>

      <div class="flex items-center gap-3 rounded-md bg-zinc-50 p-3">
        <div class="flex size-8 items-center justify-center rounded-md border border-zinc-200 bg-white text-zinc-500">
          <Command :size="15" />
        </div>

        <div class="min-w-0 flex-1">
          <p class="text-xs font-semibold text-zinc-700">
            Ikazuchi Desktop
          </p>

          <p class="mt-0.5 text-[10px] text-zinc-400">
            Version 1.0.0
          </p>
        </div>
      </div>
    </div>
  </aside>
</template>
