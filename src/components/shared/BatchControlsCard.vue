<script setup>
import BaseCard from "../ui/BaseCard.vue";

defineProps({
  title: {
    type: String,
    required: true,
  },
  description: {
    type: String,
    default: "",
  },
});

defineSlots();
</script>

<template>
  <BaseCard padded>
    <div
      class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"
    >
      <div>
        <h2 class="text-sm font-semibold text-zinc-900">{{ title }}</h2>
        <p v-if="description" class="mt-1 text-xs text-zinc-500">
          {{ description }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <slot name="actions" />
      </div>
    </div>
  </BaseCard>
</template>
