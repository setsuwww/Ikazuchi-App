<script setup>
import { computed } from "vue";
import { Code2, FileText, Gauge } from "lucide-vue-next";
import SummaryMetricsGrid from "../shared/SummaryMetricsGrid.vue";
import SizeComparison from "./SizeComparison.vue";
import BatchResultList from "../shared/BatchResultList.vue";
import OutputPreview from "./OutputPreview.vue";
import { formatFileSize } from "../../lib/utils/format";

const props = defineProps({
  batchResult: {
    type: Object,
    default: null,
  },
  previewResult: {
    type: Object,
    default: null,
  },
  successfulCount: {
    type: Number,
    default: 0,
  },
  failedCount: {
    type: Number,
    default: 0,
  },
  totalOriginalSize: {
    type: Number,
    default: 0,
  },
  totalOptimizedSize: {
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
    label: "Original size",
    value: formatFileSize(props.totalOriginalSize),
  },
  {
    icon: Code2,
    label: "Optimized size",
    value: formatFileSize(props.totalOptimizedSize),
  },
  {
    icon: Gauge,
    label: "Space saved",
    value: `${props.totalSavedPercentage.toFixed(2)}%`,
    detail: `${formatFileSize(props.totalSavedBytes)} saved`,
    accent: true,
  },
]);
</script>

<template>
  <template v-if="batchResult">
    <section class="space-y-4">
      <div>
        <h2 class="text-sm font-semibold text-zinc-900">
          Optimization results
        </h2>
        <p class="mt-1 text-xs text-zinc-500">
          Summary of all processed source files.
        </p>
      </div>

      <SummaryMetricsGrid :metrics="metrics" />

      <SizeComparison
        :original-size="totalOriginalSize"
        :optimized-size="totalOptimizedSize"
      />
    </section>

    <BatchResultList
      title="File results"
      :results="batchResult.results || []"
      :successful-count="successfulCount"
      :failed-count="failedCount"
      show-sizes
    />
  </template>

  <section v-if="previewResult" class="space-y-4">
    <div>
      <h2 class="text-sm font-semibold text-zinc-900">Source preview</h2>
      <p class="mt-1 text-xs text-zinc-500">
        Preview of the optimized content for the selected single file.
      </p>
    </div>

    <OutputPreview
      :output="previewResult.output"
      :format="previewResult.format"
    />
  </section>
</template>
