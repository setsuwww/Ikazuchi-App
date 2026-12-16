<script setup>
import { Check, LoaderCircle, RotateCcw, Save } from "lucide-vue-next";

defineProps({
  saving: {
    type: Boolean,
    default: false,
  },
  resetting: {
    type: Boolean,
    default: false,
  },
  saveStatus: {
    type: String,
    default: "",
  },
});

const emit = defineEmits(["restore", "save"]);
</script>

<template>
  <div
    class="mt-8 flex flex-wrap items-center justify-between gap-4 border-t border-zinc-200 pt-6"
  >
    <button
      type="button"
      class="inline-flex items-center gap-2 text-sm text-zinc-500 hover:text-zinc-800 disabled:opacity-50"
      :disabled="resetting || saving"
      @click="emit('restore')"
    >
      <RotateCcw :size="15" />
      Restore defaults
    </button>

    <div class="flex items-center gap-4">
      <span
        v-if="saveStatus === 'saved'"
        class="inline-flex items-center gap-1.5 text-xs text-emerald-600"
      >
        <Check :size="14" />
        Settings saved
      </span>

      <button
        type="button"
        class="inline-flex items-center gap-2 bg-violet-600 px-4 py-2.5 text-sm font-medium text-white hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="saving || resetting"
        @click="emit('save')"
      >
        <LoaderCircle v-if="saving" :size="15" class="animate-spin" />
        <Save v-else :size="15" />
        {{ saving ? "Saving..." : "Save changes" }}
      </button>
    </div>
  </div>
</template>
