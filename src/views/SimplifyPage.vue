<script setup>
import { WandSparkles } from "lucide-vue-next";
import { useSimplify } from "../composables/useSimplify";

import PageHeader from "../components/shared/PageHeader.vue";
import BatchSourceCard from "../components/shared/BatchSourceCard.vue";
import BatchOutputCard from "../components/shared/BatchOutputCard.vue";
import BatchProgressCard from "../components/shared/BatchProgressCard.vue";
import BatchResultList from "../components/shared/BatchResultList.vue";
import BatchConfirmModal from "../components/shared/BatchConfirmModal.vue";
import NoticeAlert from "../components/shared/NoticeAlert.vue";

import SimplifyQueueTable from "../components/simplify/SimplifyQueueTable.vue";
import SimplifyControlsCard from "../components/simplify/SimplifyControlsCard.vue";
import SimplifySummaryMetrics from "../components/simplify/SimplifySummaryMetrics.vue";
import SimplifyIdeWorkspace from "../components/simplify/SimplifyIdeWorkspace.vue";
import SimplifyReportPanel from "../components/simplify/SimplifyReportPanel.vue";

const {
  files,
  activeId,
  activeFile,
  singleLoading,
  simplifyingAll,
  uiError,
  batchFiles,
  sourceRoot,
  outputDir,
  batchProcessing,
  batchCancelling,
  batchScanning,
  batchError,
  batchSuccess,
  batchResult,
  showConfirmModal,
  totalFiles,
  successfulResults,
  failedResults,
  canSimplifyActiveFile,
  isBusy,
  hasSimplifiedFiles,
  displayProgress,
  summaryOriginalSize,
  summarySimplifiedSize,
  summarySavedBytes,
  summarySavedPercentage,
  handleBrowseFiles,
  handleBrowseFolder,
  cancelConfirmation,
  handleSelectFile,
  handleCreateSnippet,
  handleChangeLanguage,
  handleRemoveFile,
  handleClearAll,
  handleSourceChange,
  handleSimplifiedChange,
  handleResetActive,
  handleSimplifyActive,
  handleApplyActive,
  handleSimplifyAll,
  handleApplyAll,
  handleConfirmExport,
  handleCancelActiveRun,
} = useSimplify();
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="WandSparkles"
      title="Code Simplify"
      subtitle="Analyze complexity, apply safe simplifications, inspect diffs, and verify validation status locally."
      badge="Analyze · Simplify · Diff · Validate"
    />

    <div class="space-y-5">
      <BatchSourceCard
        :total-files="totalFiles"
        :disabled="isBusy"
        :scanning="batchScanning"
        subtitle="Drop JS/TS files or folders here, or browse your computer."
        drop-description="Folders are scanned recursively. Supported JS/TS files are added to the queue and IDE workspace automatically."
        @browse-files="handleBrowseFiles"
        @browse-folder="handleBrowseFolder"
      />

      <SimplifyQueueTable
        :files="files"
        :active-id="activeId"
        :disabled="isBusy"
        @select="handleSelectFile"
        @remove="handleRemoveFile"
        @clear="handleClearAll"
      />

      <BatchOutputCard
        :output-dir="outputDir"
        :source-root="sourceRoot"
        description="Original files remain unchanged. Applied outputs are exported into a separate directory."
        file-mode-label="File mode · Save simplified files in a separate directory"
      />

      <NoticeAlert
        v-if="uiError || batchError"
        type="error"
        title="Simplification failed"
        :message="uiError || batchError"
      />

      <NoticeAlert
        v-if="batchSuccess"
        type="success"
        :title="batchSuccess"
        message="Your original source files have not been modified."
      />

      <SimplifyControlsCard
        :has-files="Boolean(files.length)"
        :has-simplified-files="hasSimplifiedFiles"
        :is-busy="isBusy"
        :simplifying-all="simplifyingAll"
        :batch-processing="batchProcessing"
        :batch-cancelling="batchCancelling"
        @cancel="handleCancelActiveRun"
        @apply-all="handleApplyAll"
        @simplify-all="handleSimplifyAll"
      />

      <BatchProgressCard
        v-if="displayProgress.active || displayProgress.completed > 0"
        :completed="displayProgress.completed"
        :total="displayProgress.total"
        :percentage="displayProgress.percentage"
        :succeeded="displayProgress.succeeded"
        :cancelled="displayProgress.cancelled"
        :failed="displayProgress.failed"
        :source-path="displayProgress.sourcePath"
      />

      <SimplifySummaryMetrics
        v-if="hasSimplifiedFiles || batchResult"
        :original-size="summaryOriginalSize"
        :simplified-size="summarySimplifiedSize"
        :saved-bytes="summarySavedBytes"
        :saved-percentage="summarySavedPercentage"
      />

      <SimplifyIdeWorkspace
        :files="files"
        :active-file="activeFile"
        :active-id="activeId"
        :can-simplify="canSimplifyActiveFile"
        :loading="singleLoading"
        :disabled="isBusy"
        @select="handleSelectFile"
        @remove="handleRemoveFile"
        @update:source="handleSourceChange"
        @update:simplified="handleSimplifiedChange"
        @reset="handleResetActive"
        @simplify="handleSimplifyActive"
        @apply="handleApplyActive"
        @create-snippet="handleCreateSnippet"
        @change-language="handleChangeLanguage"
      />

      <SimplifyReportPanel
        v-if="activeFile?.hasAnalyzed"
        :file-name="activeFile.name"
        :findings="activeFile.findings"
        :diff="activeFile.diff"
        :validation="activeFile.validation"
        :unchanged="activeFile.unchanged"
      />

      <BatchResultList
        v-if="batchResult?.results?.length"
        title="Exported files"
        :results="batchResult.results"
        :successful-count="successfulResults.length"
        :failed-count="failedResults.length"
      />
    </div>

    <BatchConfirmModal
      :open="showConfirmModal"
      title="Confirm simplification export"
      subtitle="Review the operation before writing output files."
      confirm-label="Confirm & Apply All"
      :confirm-icon="WandSparkles"
      :file-count="batchFiles.length"
      :source-root="sourceRoot"
      :output-dir="outputDir"
      @cancel="cancelConfirmation"
      @confirm="handleConfirmExport"
    />
  </section>
</template>
