import { shallowRef } from "vue";
import { defineStore } from "pinia";

function createBatchProgress() {
  return {
    total: 0,
    completed: 0,
    succeeded: 0,
    failed: 0,
    cancelled: 0,
    sourcePath: "",
    status: "idle",
    outputPath: null,
    error: null,
  };
}

function createBatchState() {
  return {
    // shallowRef mencegah Vue membuat reactive proxy mendalam untuk ribuan path & hasil batch
    files: shallowRef([]),
    sourceRoot: "",
    outputDir: "",
    processing: false,
    cancelling: false,
    scanning: false,
    errorMessage: "",
    successMessage: "",
    batchId: "",
    batchProgress: createBatchProgress(),
    batchResult: shallowRef(null),
    previewResult: shallowRef(null),
    showConfirmModal: false,
  };
}

export const useBatchProcessorStore = defineStore("batch-processor", {
  state: () => ({
    optimizer: createBatchState(),
    simplifier: createBatchState(),
  }),

  actions: {
    getContext(mode) {
      return this[mode];
    },

    resetResults(mode) {
      const state = this.getContext(mode);

      state.batchResult = null;
      state.previewResult = null;
      state.successMessage = "";
      state.errorMessage = "";
      state.batchProgress = createBatchProgress();
    },

    resetContext(mode) {
      const state = this.getContext(mode);
      Object.assign(state, createBatchState());
    },
  },
});
