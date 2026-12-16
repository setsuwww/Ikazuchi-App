import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import {
  clearHistory,
  deleteHistoryItem,
  getHistory,
} from "../lib/tauri/commands";
import { formatFileError } from "../lib/utils/format";
import { debounce } from "../lib/utils/timing";

export const HISTORY_FILTER_OPTIONS = [
  { value: "all", label: "All" },
  { value: "optimize", label: "Optimize" },
  { value: "simplify", label: "Simplify" },
];

export function formatTimeDisplay(waktu) {
  if (!waktu) return "-";
  const h = String(waktu.jam ?? 0).padStart(2, "0");
  const m = String(waktu.menit ?? 0).padStart(2, "0");
  const s = String(waktu.detik ?? 0).padStart(2, "0");
  const clock = waktu.waktu || `${h}:${m}:${s}`;
  return waktu.tanggal ? `${waktu.tanggal} · ${clock}` : clock;
}

export function useHistory() {
  // shallowRef menghindari pembuatan deep reactive proxy pada ratusan/ribuan log riwayat dari Rust
  const historyItems = shallowRef([]);
  const loading = ref(false);
  const deletingId = ref("");
  const clearing = ref(false);
  const showClearModal = ref(false);
  const errorMessage = ref("");

  const search = ref("");
  const debouncedQuery = ref("");
  const filter = ref("all");

  // Debounce pencarian agar tidak mem-filter ulang list besar pada setiap ketukan keyboard
  const applySearchFilter = debounce((value) => {
    debouncedQuery.value = value.trim().toLowerCase();
  }, 150);

  watch(search, (value) => {
    if (!value.trim()) {
      applySearchFilter.cancel();
      debouncedQuery.value = "";
      return;
    }
    applySearchFilter(value);
  });

  const filteredHistory = computed(() => {
    const query = debouncedQuery.value;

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
      (sum, item) => sum + (item.before?.ukuranFile ?? 0),
      0,
    ),
  );

  const totalAfterBytes = computed(() =>
    historyItems.value.reduce(
      (sum, item) => sum + (item.after?.ukuran ?? 0),
      0,
    ),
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

  function openClearModal() {
    showClearModal.value = true;
  }

  function closeClearModal() {
    if (clearing.value) return;
    showClearModal.value = false;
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

  onMounted(() => {
    void fetchHistory();
  });

  onBeforeUnmount(() => {
    applySearchFilter.cancel();
  });

  return {
    historyItems,
    loading,
    deletingId,
    clearing,
    showClearModal,
    errorMessage,
    search,
    filter,
    filterOptions: HISTORY_FILTER_OPTIONS,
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
  };
}
