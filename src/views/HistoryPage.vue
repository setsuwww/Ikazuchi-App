<script setup>
import { History } from "lucide-vue-next";
import { useHistory } from "../composables/useHistory";

import PageHeader from "../components/shared/PageHeader.vue";
import NoticeAlert from "../components/shared/NoticeAlert.vue";
import HistorySummaryMetrics from "../components/history/HistorySummaryMetrics.vue";
import HistoryListCard from "../components/history/HistoryListCard.vue";
import HistoryClearModal from "../components/history/HistoryClearModal.vue";

const {
  historyItems,
  loading,
  deletingId,
  clearing,
  showClearModal,
  errorMessage,
  search,
  filter,
  filterOptions,
  filteredHistory,
  totalOriginalBytes,
  totalAfterBytes,
  totalSavedBytes,
  totalSavedPercentage,
  fetchHistory,
  handleDeleteItem,
  openClearModal,
  closeClearModal,
  confirmClearHistory,
} = useHistory();
</script>

<template>
  <section class="mx-auto max-w-350 space-y-7 p-8">
    <PageHeader
      :icon="History"
      title="History"
      subtitle="Review local file optimization and simplification records with before and after comparisons."
      badge="Local history"
    />

    <div class="space-y-5">
      <NoticeAlert
        v-if="errorMessage"
        type="error"
        title="Unable to load history"
        :message="errorMessage"
      />

      <HistorySummaryMetrics
        v-if="historyItems.length"
        :total-entries="historyItems.length"
        :total-original-bytes="totalOriginalBytes"
        :total-after-bytes="totalAfterBytes"
        :total-saved-bytes="totalSavedBytes"
        :total-saved-percentage="totalSavedPercentage"
      />

      <HistoryListCard
        :items="filteredHistory"
        :total-count="historyItems.length"
        v-model:search="search"
        v-model:filter="filter"
        :filter-options="filterOptions"
        :loading="loading"
        :clearing="clearing"
        :deleting-id="deletingId"
        @refresh="fetchHistory"
        @request-clear="openClearModal"
        @delete="handleDeleteItem"
      />
    </div>

    <HistoryClearModal
      :open="showClearModal"
      :entry-count="historyItems.length"
      :clearing="clearing"
      @cancel="closeClearModal"
      @confirm="confirmClearHistory"
    />
  </section>
</template>
