<script setup>
import { Zap } from "lucide-vue-next";
import { useOptimizer } from "../composables/useOptimizer";

import PageHeader from "../components/shared/PageHeader.vue";
import BatchSourceCard from "../components/shared/BatchSourceCard.vue";
import BatchOutputCard from "../components/shared/BatchOutputCard.vue";
import BatchProgressCard from "../components/shared/BatchProgressCard.vue";
import BatchConfirmModal from "../components/shared/BatchConfirmModal.vue";
import NoticeAlert from "../components/shared/NoticeAlert.vue";

import OptimizerQueueCard from "../components/optimizer/OptimizerQueueCard.vue";
import OptimizerControlsCard from "../components/optimizer/OptimizerControlsCard.vue";
import OptimizerResultsSection from "../components/optimizer/OptimizerResultsSection.vue";
import EnginePanel from "../components/optimizer/EnginePanel.vue";
import ProcessingPanel from "../components/optimizer/ProcessingPanel.vue";
import TipCard from "../components/optimizer/TipCard.vue";

const {
  files,
  sourceRoot,
  outputDir,
  processing,
  cancelling,
  scanning,
  errorMessage,
  successMessage,
  batchProgress,
  batchResult,
  previewResult,
  showConfirmModal,
  totalFiles,
  canStart,
  progressPercentage,
  successfulResults,
  failedResults,
  totalOriginalSize,
  totalOptimizedSize,
  totalSavedBytes,
  totalSavedPercentage,
  handleBrowseFiles,
  handleBrowseFolder,
  removeFile,
  clearFiles,
  startOptimization,
  cancelConfirmation,
  confirmOptimization,
  cancelOptimization,
} = useOptimizer();
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="Zap"
      title="Minify & Optimizer"
      subtitle="Minify and optimize your source code locally with the Rust engine."
      badge="Local processing"
    />

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
      <div class="min-w-0 space-y-5">
        <BatchSourceCard
          :total-files="totalFiles"
          :disabled="processing"
          :scanning="scanning"
          @browse-files="handleBrowseFiles"
          @browse-folder="handleBrowseFolder"
        />

        <OptimizerQueueCard
          :files="files"
          :disabled="processing"
          @remove="removeFile"
          @clear="clearFiles"
        />

        <BatchOutputCard
          :output-dir="outputDir"
          :source-root="sourceRoot"
          description="Original files remain unchanged. Optimized files are saved into a separate directory."
          file-mode-label="File mode · Save optimized files in a separate directory"
        />

        <NoticeAlert
          v-if="errorMessage"
          type="error"
          title="Optimization failed"
          :message="errorMessage"
        />

        <NoticeAlert
          v-if="successMessage"
          type="success"
          :title="successMessage"
          message="Your original source files have not been modified."
        />

        <OptimizerControlsCard
          :can-start="canStart"
          :processing="processing"
          :cancelling="cancelling"
          @start="startOptimization"
          @cancel="cancelOptimization"
        />

        <BatchProgressCard
          v-if="processing || batchProgress.completed > 0"
          :completed="batchProgress.completed"
          :total="batchProgress.total"
          :percentage="progressPercentage"
          :succeeded="batchProgress.succeeded"
          :cancelled="batchProgress.cancelled"
          :failed="batchProgress.failed"
          :source-path="batchProgress.sourcePath"
        />

        <OptimizerResultsSection
          :batch-result="batchResult"
          :preview-result="previewResult"
          :successful-count="successfulResults.length"
          :failed-count="failedResults.length"
          :total-original-size="totalOriginalSize"
          :total-optimized-size="totalOptimizedSize"
          :total-saved-bytes="totalSavedBytes"
          :total-saved-percentage="totalSavedPercentage"
        />
      </div>

      <aside class="space-y-4">
        <EnginePanel />
        <ProcessingPanel />
        <TipCard />
      </aside>
    </div>

    <BatchConfirmModal
      :open="showConfirmModal"
      title="Confirm optimization"
      subtitle="Review the operation before continuing."
      confirm-label="Confirm & Optimize"
      :confirm-icon="Zap"
      :file-count="files.length"
      :source-root="sourceRoot"
      :output-dir="outputDir"
      @cancel="cancelConfirmation"
      @confirm="confirmOptimization"
    />
  </section>
</template>
