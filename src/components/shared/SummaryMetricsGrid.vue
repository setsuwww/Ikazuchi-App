<script setup>
import ResultMetric from "../optimizer/ResultMetric.vue";

defineProps({
  metrics: {
    type: Array,
    default: () => [],
  },
});
</script>

<template>
  <div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
    <ResultMetric
      v-for="metric in metrics"
      :key="metric.label"
      :icon="metric.icon"
      :label="metric.label"
      :value="metric.value"
      :detail="metric.detail || ''"
      :accent="Boolean(metric.accent)"
    />
  </div>
</template>
