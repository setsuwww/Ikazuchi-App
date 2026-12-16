<script setup>
import { computed, onMounted, ref } from "vue";
import {
  ArrowRight,
  CircleAlert,
  Clock,
  Code2,
  FileText,
  Gauge,
  History,
  LoaderCircle,
  RefreshCw,
  Search,
  Trash2,
  WandSparkles,
  X,
  Zap,
} from "lucide-vue-next";

import PageHeader from "../components/shared/PageHeader.vue";
import ResultMetric from "../components/optimizer/ResultMetric.vue";

import { formatFileSize, formatFileError } from "../lib/tauri/filesystem.js";
import {
  getHistory,
  deleteHistoryItem,
  clearHistory,
} from "../lib/tauri/commands.js";

const historyItems = ref([]);
const loading = ref(false);
const deletingId = ref("");
const clearing = ref(false);
const showClearModal = ref(false);
const errorMessage = ref("");

const search = ref("");
const filter = ref("all");

const filterOptions = [
  { value: "all", label: "All" },
  { value: "optimize", label: "Optimize" },
  { value: "simplify", label: "Simplify" },
];

const filteredHistory = computed(() => {
  const query = search.value.trim().toLowerCase();

  return historyItems.value.filter((item) => {
    const matchesFilter =
      filter.value === "all" || item.operation === filter.value;

    const matchesSearch =
      !query ||
      item.before?.namaFile?.toLowerCase().includes(query) ||
      item.before?.lokasiFile?.toLowerCase().includes(query) ||
      item.after?.nama?.toLowerCase().includes(query) ||
      item.after?.lokasi?.toLowerCase().includes(query) ||
      item.before?.extensi?.toLowerCase().includes(query);

    return matchesFilter && matchesSearch;
  });
});

const totalOriginalBytes = computed(() =>
  historyItems.value.reduce(
    (sum, item) => sum + (item.before?.ukuranFile || 0),
    0,
  ),
);

const totalAfterBytes = computed(() =>
  historyItems.value.reduce((sum, item) => sum + (item.after?.ukuran || 0), 0),
);

const totalSavedBytes = computed(() =>
  Math.max(0, totalOriginalBytes.value - totalAfterBytes.value),
);

const totalSavedPercentage = computed(() => {
  if (!totalOriginalBytes.value) return 0;
  return (totalSavedBytes.value / totalOriginalBytes.value) * 100;
});

async function fetchHistory() {
  if (loading.value) return;
  loading.value = true;
  errorMessage.value = "";

  try {
    const data = await getHistory();
    historyItems.value = Array.isArray(data) ? data : [];
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    loading.value = false;
  }
}

async function handleDeleteItem(id) {
  if (!id || deletingId.value) return;
  deletingId.value = id;
  errorMessage.value = "";

  try {
    await deleteHistoryItem(id);
    historyItems.value = historyItems.value.filter((item) => item.id !== id);
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    deletingId.value = "";
  }
}

async function confirmClearHistory() {
  if (clearing.value) return;
  clearing.value = true;
  errorMessage.value = "";

  try {
    await clearHistory();
    historyItems.value = [];
    showClearModal.value = false;
  } catch (error) {
    errorMessage.value = formatFileError(error);
  } finally {
    clearing.value = false;
  }
}

function formatTimeDisplay(waktu) {
  if (!waktu) return "-";
  const h = String(waktu.jam ?? 0).padStart(2, "0");
  const m = String(waktu.menit ?? 0).padStart(2, "0");
  const s = String(waktu.detik ?? 0).padStart(2, "0");
  const clock = waktu.waktu || `${h}:${m}:${s}`;
  return waktu.tanggal ? `${waktu.tanggal} · ${clock}` : clock;
}

onMounted(fetchHistory);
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
      <!-- Error Notice -->
      <div
        v-if="errorMessage"
        class="flex items-start gap-3 rounded-lg border border-red-200 bg-red-50 p-4"
      >
        <CircleAlert :size="17" class="mt-0.5 shrink-0 text-red-600" />
        <div class="min-w-0">
          <p class="text-xs font-semibold text-red-800">
            Unable to load history
          </p>
          <p class="mt-1 text-xs text-red-700">{{ errorMessage }}</p>
        </div>
      </div>

      <!-- Summary Metrics -->
      <section
        v-if="historyItems.length"
        class="grid grid-cols-1 gap-3 sm:grid-cols-3"
      >
        <ResultMetric
          :icon="FileText"
          label="Recorded operations"
          :value="String(historyItems.length)"
          :detail="`${formatFileSize(totalOriginalBytes)} original total`"
        />

        <ResultMetric
          :icon="Code2"
          label="Total output size"
          :value="formatFileSize(totalAfterBytes)"
          detail="Across all processed files"
        />

        <ResultMetric
          :icon="Gauge"
          label="Total space saved"
          :value="`${totalSavedPercentage.toFixed(2)}%`"
          :detail="`${formatFileSize(totalSavedBytes)} saved`"
          accent
        />
      </section>

      <!-- History List Card -->
      <section class="overflow-hidden rounded-lg border border-zinc-200 bg-white">
        <!-- Toolbar Header -->
        <div
          class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
        >
          <div>
            <h2 class="text-sm font-semibold text-zinc-900">
              Activity records
            </h2>
            <p class="mt-1 text-xs text-zinc-500">
              {{ filteredHistory.length }} of {{ historyItems.length }} entries
              shown
            </p>
          </div>

          <div class="flex flex-wrap items-center gap-2">
            <!-- Search -->
            <div class="relative">
              <Search
                :size="14"
                class="absolute top-1/2 left-3 -translate-y-1/2 text-zinc-400"
              />
              <input
                v-model="search"
                type="search"
                placeholder="Search file or path..."
                class="h-8 w-48 rounded-full border border-zinc-200 bg-zinc-50/70 pr-3 pl-8 text-xs text-zinc-700 outline-none transition focus:border-violet-400 focus:bg-white sm:w-56"
              />
            </div>

            <!-- Segmented Pill Filter -->
            <div
              role="tablist"
              aria-label="Filter history by operation"
              class="inline-flex items-center rounded-full border border-zinc-200 bg-zinc-100/90 p-0.5"
            >
              <button
                v-for="option in filterOptions"
                :key="option.value"
                type="button"
                role="tab"
                :aria-selected="filter === option.value"
                class="h-[26px] shrink-0 rounded-full px-3 text-[11px] font-medium transition-all"
                :class="
                  filter === option.value
                    ? 'bg-white text-violet-700 shadow-xs'
                    : 'text-zinc-500 hover:text-zinc-800'
                "
                @click="filter = option.value"
              >
                {{ option.label }}
              </button>
            </div>

            <!-- Refresh -->
            <button
              type="button"
              :disabled="loading"
              class="button-outline inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-medium"
              @click="fetchHistory"
            >
              <RefreshCw
                :size="13"
                :class="loading ? 'animate-spin' : ''"
              />
              Refresh
            </button>

            <!-- Clear All -->
            <button
              v-if="historyItems.length"
              type="button"
              :disabled="loading || clearing"
              class="inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-medium text-zinc-500 transition hover:bg-red-50 hover:text-red-600 disabled:opacity-40"
              @click="showClearModal = true"
            >
              <Trash2 :size="13" />
              Clear all
            </button>
          </div>
        </div>

        <!-- Loading State -->
        <div
          v-if="loading && !historyItems.length"
          class="flex min-h-60 items-center justify-center gap-2 text-xs text-zinc-500"
        >
          <LoaderCircle :size="16" class="animate-spin text-violet-600" />
          Loading history...
        </div>

        <!-- History Items -->
        <div
          v-else-if="filteredHistory.length"
          class="divide-y divide-zinc-100"
        >
          <article
            v-for="item in filteredHistory"
            :key="item.id"
            class="space-y-3 px-5 py-4 transition-colors hover:bg-zinc-50/50"
          >
            <!-- Row Header: Operation + Timestamp + Delete -->
            <div class="flex flex-wrap items-center justify-between gap-3">
              <div class="flex flex-wrap items-center gap-2.5">
                <div
                  class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg"
                  :class="
                    item.operation === 'simplify'
                      ? 'bg-amber-50 text-amber-600'
                      : 'bg-violet-50 text-violet-600'
                  "
                >
                  <WandSparkles
                    v-if="item.operation === 'simplify'"
                    :size="15"
                  />
                  <Zap v-else :size="15" />
                </div>

                <span
                  class="rounded-full border px-2.5 py-0.5 text-[10px] font-semibold uppercase tracking-wide"
                  :class="
                    item.operation === 'simplify'
                      ? 'border-amber-200 bg-amber-50 text-amber-700'
                      : 'border-violet-200 bg-violet-50 text-violet-700'
                  "
                >
                  {{ item.operation }}
                </span>

                <span
                  class="rounded-full bg-zinc-100 px-2 py-0.5 text-[10px] font-medium uppercase text-zinc-500"
                >
                  {{ item.before?.extensi || "FILE" }}
                </span>

                <span
                  class="rounded-full px-2 py-0.5 font-mono text-[10px] font-semibold tabular-nums"
                  :class="
                    item.savedBytes >= 0
                      ? 'bg-emerald-50 text-emerald-700'
                      : 'bg-rose-50 text-rose-700'
                  "
                >
                  {{ item.savedBytes >= 0 ? "-" : "+"
                  }}{{ Math.abs(item.savedPercentage || 0).toFixed(2) }}%
                  ({{ formatFileSize(Math.abs(item.savedBytes || 0)) }})
                </span>
              </div>

              <div class="flex items-center gap-3">
                <div
                  class="inline-flex items-center gap-1.5 font-mono text-[11px] tabular-nums text-zinc-400"
                >
                  <Clock :size="12" />
                  <span>{{ formatTimeDisplay(item.waktu) }}</span>
                </div>

                <button
                  type="button"
                  :disabled="deletingId === item.id"
                  class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-red-500 hover:text-red-50 disabled:opacity-40"
                  aria-label="Delete history entry"
                  title="Delete entry"
                  @click="handleDeleteItem(item.id)"
                >
                  <LoaderCircle
                    v-if="deletingId === item.id"
                    :size="13"
                    class="animate-spin"
                  />
                  <X v-else :size="14" />
                </button>
              </div>
            </div>

            <!-- Before -> After Grid -->
            <div
              class="grid grid-cols-1 items-center gap-3 lg:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]"
            >
              <!-- Before -->
              <div
                class="min-w-0 rounded-lg border border-zinc-200/80 bg-zinc-50/70 px-3.5 py-2.5"
              >
                <div class="flex items-center justify-between gap-2">
                  <span
                    class="text-[10px] font-semibold uppercase tracking-wider text-zinc-400"
                  >
                    Before
                  </span>
                  <span
                    class="font-mono text-xs font-semibold tabular-nums text-zinc-700"
                  >
                    {{ formatFileSize(item.before?.ukuranFile || 0) }}
                  </span>
                </div>

                <p class="mt-1 truncate text-xs font-medium text-zinc-800">
                  {{ item.before?.namaFile }}
                </p>

                <p
                  class="mt-0.5 truncate font-mono text-[11px] text-zinc-400"
                  :title="item.before?.lokasiFile"
                >
                  {{ item.before?.lokasiFile }}
                </p>
              </div>

              <!-- Arrow -->
              <div
                class="hidden items-center justify-center text-zinc-300 lg:flex"
                aria-hidden="true"
              >
                <ArrowRight :size="16" />
              </div>

              <!-- After -->
              <div
                class="min-w-0 rounded-lg border border-zinc-200/80 bg-white px-3.5 py-2.5"
              >
                <div class="flex items-center justify-between gap-2">
                  <span
                    class="text-[10px] font-semibold uppercase tracking-wider text-violet-600"
                  >
                    After
                  </span>
                  <span
                    class="font-mono text-xs font-semibold tabular-nums text-emerald-700"
                  >
                    {{ formatFileSize(item.after?.ukuran || 0) }}
                  </span>
                </div>

                <p class="mt-1 truncate text-xs font-medium text-zinc-800">
                  {{ item.after?.nama }}
                </p>

                <p
                  class="mt-0.5 truncate font-mono text-[11px] text-zinc-400"
                  :title="item.after?.lokasi"
                >
                  {{ item.after?.lokasi }}
                </p>
              </div>
            </div>
          </article>
        </div>

        <!-- Empty State -->
        <div
          v-else
          class="flex min-h-64 flex-col items-center justify-center px-6 text-center"
        >
          <div
            class="flex h-11 w-11 items-center justify-center rounded-lg bg-zinc-100 text-zinc-400"
          >
            <History :size="20" />
          </div>

          <p class="mt-3 text-sm font-medium text-zinc-700">
            {{
              historyItems.length
                ? "No matching history entries"
                : "No history recorded yet"
            }}
          </p>

          <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-400">
            {{
              historyItems.length
                ? "Try changing your search keyword or operation filter."
                : "Your completed optimization and simplification records will appear here."
            }}
          </p>
        </div>
      </section>
    </div>

    <!-- Clear All Confirmation Modal -->
    <Teleport to="body">
      <Transition
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="opacity-0"
        enter-to-class="opacity-100"
        leave-active-class="transition duration-150 ease-in"
        leave-from-class="opacity-100"
        leave-to-class="opacity-0"
      >
        <div
          v-if="showClearModal"
          class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-sm"
          @click.self="showClearModal = false"
          @keydown.esc="showClearModal = false"
        >
          <div
            class="w-full max-w-md rounded-lg border border-zinc-200 bg-white p-6 shadow-xl"
            role="dialog"
            aria-modal="true"
            aria-labelledby="clear-history-title"
          >
            <div class="flex items-start gap-3">
              <div
                class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-red-50 text-red-600"
              >
                <Trash2 :size="19" />
              </div>

              <div>
                <h2
                  id="clear-history-title"
                  class="text-base font-semibold text-zinc-900"
                >
                  Clear all history?
                </h2>
                <p class="mt-1 text-xs leading-5 text-zinc-500">
                  All {{ historyItems.length }} recorded history entries will be
                  permanently removed. Your source and output files on disk will
                  not be affected.
                </p>
              </div>
            </div>

            <div class="mt-6 flex justify-end gap-2">
              <button
                type="button"
                :disabled="clearing"
                class="button-outline inline-flex h-9 items-center rounded-full px-4 text-xs font-medium"
                @click="showClearModal = false"
              >
                Cancel
              </button>

              <button
                type="button"
                :disabled="clearing"
                class="inline-flex h-9 items-center gap-2 rounded-full bg-red-600 px-4 text-xs font-medium text-white transition hover:bg-red-700 disabled:opacity-50"
                @click="confirmClearHistory"
              >
                <LoaderCircle
                  v-if="clearing"
                  :size="14"
                  class="animate-spin"
                />
                <Trash2 v-else :size="14" />
                {{ clearing ? "Clearing..." : "Clear All" }}
              </button>
            </div>
          </div>
        </div>
      </Transition>
    </Teleport>
  </section>
</template>
