<script setup>
import { ref } from "vue";
import { ArrowUpRight, FileCode2, FolderOpen, ScanSearch } from "lucide-vue-next";
import { useRouter } from "vue-router";
import IkazuchiMascot from "../components/mascot/IkazuchiMascot.vue";

const router = useRouter();
const mascotPose = ref("idle");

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
  <section class="mx-auto w-full max-w-350 space-y-8 p-8">
    <!-- Welcome Section -->
    <div class="flex flex-col gap-6 md:flex-row md:items-center md:justify-between">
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

      <!-- Mascot & Speech Bubble -->
      <div class="flex items-center gap-3 self-start sm:gap-4 md:self-auto">
        <div class="speech-bubble-enter">
          <div
            class="speech-bubble-float relative max-w-[230px] rounded-md border border-zinc-200 bg-white px-3.5 py-2.5 sm:max-w-xs"
          >
            <p class="text-xs font-medium leading-5 text-zinc-800">
              Hai! Selamat datang di
              <span class="font-semibold text-violet-600">Ikazuchi</span>
            </p>
            <p class="mt-0.5 text-[11px] leading-4 text-zinc-500">
              Siap mengoptimalkan kode hari ini?
            </p>

            <!-- Ekor bubble mengarah ke mascot -->
            <span
              aria-hidden="true"
              class="absolute top-1/2 -right-[5px] h-2.5 w-2.5 -translate-y-1/2 rotate-45 border-t border-r border-zinc-200 bg-white"
            />
          </div>
        </div>

        <div
          class="shrink-0"
          @pointerenter="mascotPose = 'scratch'"
          @pointerleave="mascotPose = 'idle'"
        >
          <IkazuchiMascot :pose="mascotPose" size="lg" />
        </div>
      </div>
    </div>

    <!-- Quick Actions -->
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

    <!-- Recent Activity -->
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

<style scoped>
.speech-bubble-enter {
  animation: bubble-enter 0.35s ease-out both;
}

.speech-bubble-float {
  animation: bubble-float 4s ease-in-out infinite;
}

@keyframes bubble-enter {
  from {
    opacity: 0;
    transform: translateY(6px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

@keyframes bubble-float {
  0%,
  100% {
    transform: translateY(0);
  }
  50% {
    transform: translateY(-3px);
  }
}

@media (prefers-reduced-motion: reduce) {
  .speech-bubble-enter,
  .speech-bubble-float {
    animation: none;
  }
}
</style>
