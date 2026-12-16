<script setup>
import { computed } from "vue";
import { Code2, FileText, Gauge } from "lucide-vue-next";
import SummaryMetricsGrid from "../shared/SummaryMetricsGrid.vue";
import { formatFileSize } from "../../lib/utils/format";

const props = defineProps({
  originalSize: {
    type: Number,
    default: 0,
  },
  simplifiedSize: {
    type: Number,
    default: 0,
  },
  savedBytes: {
    type: Number,
    default: 0,
  },
  savedPercentage: {
    type: Number,
    default: 0,
  },
});

const metrics = computed(() => [
  {
    icon: FileText,
    label: "Original size",
    value: formatFileSize(props.originalSize),
  },
  {
    icon: Code2,
    label: "Simplified size",
    value: formatFileSize(props.simplifiedSize),
  },
  {
    icon: Gauge,
    label: "Space saved",
    value: `${props.savedPercentage.toFixed(2)}%`,
    detail: `${formatFileSize(props.savedBytes)} saved`,
    accent: true,
  },
]);
</script>

<template>
  <SummaryMetricsGrid :metrics="metrics" />
</template>
