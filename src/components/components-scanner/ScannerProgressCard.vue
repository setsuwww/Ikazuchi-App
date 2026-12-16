<script setup>
import BaseCard from "../ui/BaseCard.vue";
import BaseBadge from "../ui/BaseBadge.vue";

defineProps({
  progress: {
    type: Number,
    default: 0,
  },
  threshold: {
    type: Number,
    default: 500,
  },
});
</script>

<template>
  <BaseCard padded shadow>
    <div class="flex items-center justify-between gap-3">
      <div>
        <h2 class="text-sm font-semibold text-zinc-900">Analysis progress</h2>
        <p class="mt-0.5 text-xs text-zinc-500">
          Checking files against the
          {{ threshold.toLocaleString("en-US") }} line threshold
        </p>
      </div>

      <BaseBadge variant="accent" bordered mono>
        {{ progress }}%
      </BaseBadge>
    </div>

    <div class="mt-4 h-1.5 overflow-hidden rounded-full bg-zinc-100">
      <div
        class="h-full rounded-full bg-violet-600 transition-all duration-200"
        :style="{ width: `${progress}%` }"
      />
    </div>
  </BaseCard>
</template>
