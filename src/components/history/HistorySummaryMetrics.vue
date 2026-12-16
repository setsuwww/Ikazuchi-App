<script setup>
import { computed } from "vue";
import { Code2, FileText, Gauge } from "lucide-vue-next";
import SummaryMetricsGrid from "../shared/SummaryMetricsGrid.vue";
import { formatFileSize } from "../../lib/utils/format";

const props = defineProps({
  totalEntries: {
    type: Number,
    default: 0,
  },
  totalOriginalBytes: {
    type: Number,
    default: 0,
  },
  totalAfterBytes: {
    type: Number,
    default: 0,
  },
  totalSavedBytes: {
    type: Number,
    default: 0,
  },
  totalSavedPercentage: {
    type: Number,
    default: 0,
  },
});

const metrics = computed(() => [
  {
    icon: FileText,
    label: "Recorded operations",
    value: String(props.totalEntries),
    detail: `${formatFileSize(props.totalOriginalBytes)} original total`,
  },
  {
    icon: Code2,
    label: "Total output size",
    value: formatFileSize(props.totalAfterBytes),
    detail: "Across all processed files",
  },
  {
    icon: Gauge,
    label: "Total space saved",
    value: `${props.totalSavedPercentage.toFixed(2)}%`,
    detail: `${formatFileSize(props.totalSavedBytes)} saved`,
    accent: true,
  },
]);
</script>

<template>
  <SummaryMetricsGrid :metrics="metrics" />
</template>
