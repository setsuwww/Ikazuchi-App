<script setup>
import { Trash2 } from "lucide-vue-next";
import BaseModal from "../ui/BaseModal.vue";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  entryCount: {
    type: Number,
    default: 0,
  },
  clearing: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["cancel", "confirm"]);
</script>

<template>
  <BaseModal
    :open="open"
    max-width="md"
    labelled-by="clear-history-title"
    @close="emit('cancel')"
  >
    <div class="flex items-start gap-3">
      <div
        v-once
        class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-red-50 text-red-600"
      >
        <Trash2 :size="19" />
      </div>

      <div>
        <h2
          v-once
          id="clear-history-title"
          class="text-base font-semibold text-zinc-900"
        >
          Clear all history?
        </h2>
        <p class="mt-1 text-xs leading-5 text-zinc-500">
          All {{ entryCount }} recorded history entries will be permanently
          removed. Your source and output files on disk will not be affected.
        </p>
      </div>
    </div>

    <div class="mt-6 flex justify-end gap-2">
      <BaseButton
        variant="outline"
        :disabled="clearing"
        @click="emit('cancel')"
      >
        Cancel
      </BaseButton>

      <BaseButton
        variant="danger"
        :loading="clearing"
        @click="emit('confirm')"
      >
        <template #icon>
          <Trash2 :size="14" />
        </template>
        {{ clearing ? "Clearing..." : "Clear All" }}
      </BaseButton>
    </div>
  </BaseModal>
</template>
