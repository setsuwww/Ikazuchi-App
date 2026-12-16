<script setup>
import { FileSearch } from "lucide-vue-next";
import { useComponentsScanner } from "../composables/useComponentsScanner";

import PageHeader from "../components/shared/PageHeader.vue";
import NoticeAlert from "../components/shared/NoticeAlert.vue";
import ScannerToolbar from "../components/components-scanner/ScannerToolbar.vue";
import ScannerProgressCard from "../components/components-scanner/ScannerProgressCard.vue";
import ScannerSummary from "../components/components-scanner/ScannerSummary.vue";
import ScannerFileList from "../components/components-scanner/ScannerFileList.vue";
import ScannerThresholdPanel from "../components/components-scanner/ScannerThresholdPanel.vue";
import ScannerTipCard from "../components/components-scanner/ScannerTipCard.vue";

const {
  results,
  threshold,
  scanning,
  progress,
  errorMessage,
  totalFiles,
  warningFiles,
  safeFiles,
  failedFiles,
  totalLines,
  browseFiles,
  browseFolder,
  removeFile,
  clearFiles,
  setThreshold,
} = useComponentsScanner();
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="FileSearch"
      title="Components Scanner"
      subtitle="Analyze your source files and identify files that may benefit from component separation."
      badge="Local analysis"
    />

    <div class="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,1fr)_300px]">
      <div class="min-w-0 space-y-5">
        <ScannerToolbar
          :total-files="totalFiles"
          :scanning="scanning"
          :has-files="totalFiles > 0"
          @browse-files="browseFiles"
          @browse-folder="browseFolder"
          @clear="clearFiles"
        />

        <ScannerProgressCard
          v-if="scanning"
          :progress="progress"
          :threshold="threshold"
        />

        <NoticeAlert
          v-if="errorMessage"
          type="error"
          title="Analysis failed"
          :message="errorMessage"
        />

        <template v-if="totalFiles">
          <ScannerSummary
            :total="totalFiles"
            :warnings="warningFiles.length"
            :safe="safeFiles.length"
            :failed="failedFiles.length"
            :lines="totalLines"
            :threshold="threshold"
          />

          <ScannerFileList
            :files="results"
            :threshold="threshold"
            @remove="removeFile"
          />
        </template>
      </div>

      <aside class="space-y-4">
        <ScannerThresholdPanel
          :threshold="threshold"
          :disabled="scanning"
          @update:threshold="(value, immediate) => setThreshold(value, immediate)"
        />

        <ScannerTipCard />
      </aside>
    </div>
  </section>
</template>
