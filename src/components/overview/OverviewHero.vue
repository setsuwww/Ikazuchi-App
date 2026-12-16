<script setup>
import { ref } from "vue";
import IkazuchiMascot from "../mascot/IkazuchiMascot.vue";

const mascotPose = ref("idle");
</script>

<template>
  <div class="flex flex-col gap-6 md:flex-row md:items-center md:justify-between">
    <div v-once class="space-y-2">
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

    <div class="flex items-center gap-3 self-start sm:gap-4 md:self-auto">
      <div v-once class="speech-bubble-enter">
        <div
          class="speech-bubble-float relative max-w-57.5 rounded-md border border-zinc-200 bg-white px-3.5 py-2.5 sm:max-w-xs"
        >
          <p class="text-xs font-medium leading-5 text-zinc-800">
            Hai! Selamat datang di
            <span class="font-semibold text-violet-600">Ikazuchi</span>
          </p>
          <p class="mt-0.5 text-[11px] leading-4 text-zinc-500">
            Siap mengoptimalkan kode hari ini?
          </p>

          <span
            aria-hidden="true"
            class="absolute top-1/2 -right-1.25 h-2.5 w-2.5 -translate-y-1/2 rotate-45 border-t border-r border-zinc-200 bg-white"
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
