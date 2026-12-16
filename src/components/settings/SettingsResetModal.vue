<script setup>
import { RotateCcw } from "lucide-vue-next";
import BaseModal from "../ui/BaseModal.vue";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  resetting: {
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
    labelled-by="restore-settings-title"
    @close="emit('cancel')"
  >
    <div v-once class="flex items-start gap-3">
      <div
        class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-amber-50 text-amber-600"
      >
        <RotateCcw :size="19" />
      </div>

      <div>
        <h2
          id="restore-settings-title"
          class="text-base font-semibold text-zinc-900"
        >
          Restore default settings?
        </h2>
        <p class="mt-1 text-xs leading-5 text-zinc-500">
          All appearance, editor, and processing preferences will be reset to
          their default values.
        </p>
      </div>
    </div>

    <div class="mt-6 flex justify-end gap-2">
      <BaseButton
        variant="outline"
        :disabled="resetting"
        @click="emit('cancel')"
      >
        Cancel
      </BaseButton>

      <BaseButton
        variant="amber"
        :loading="resetting"
        @click="emit('confirm')"
      >
        <template #icon>
          <RotateCcw :size="14" />
        </template>
        {{ resetting ? "Restoring..." : "Restore Defaults" }}
      </BaseButton>
    </div>
  </BaseModal>
</template>
