<script setup>
import { Ban, Check, WandSparkles } from "lucide-vue-next";
import BatchControlsCard from "../shared/BatchControlsCard.vue";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  hasFiles: {
    type: Boolean,
    default: false,
  },
  hasSimplifiedFiles: {
    type: Boolean,
    default: false,
  },
  isBusy: {
    type: Boolean,
    default: false,
  },
  simplifyingAll: {
    type: Boolean,
    default: false,
  },
  batchProcessing: {
    type: Boolean,
    default: false,
  },
  batchCancelling: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["cancel", "apply-all", "simplify-all"]);
</script>

<template>
  <BatchControlsCard
    title="Simplify & Apply"
    description="Simplify all queued files to preview in the IDE, then apply to export to the output path."
  >
    <template #actions>
      <BaseButton
        v-if="isBusy"
        variant="outline"
        :disabled="batchCancelling"
        @click="emit('cancel')"
      >
        <template #icon>
          <Ban :size="14" />
        </template>
        {{ batchCancelling ? "Cancelling..." : "Cancel" }}
      </BaseButton>

      <BaseButton
        variant="outline"
        :disabled="!hasFiles || isBusy || !hasSimplifiedFiles"
        :loading="batchProcessing"
        @click="emit('apply-all')"
      >
        <template #icon>
          <Check :size="14" />
        </template>
        {{ batchProcessing ? "Applying..." : "Apply All" }}
      </BaseButton>

      <BaseButton
        variant="primary"
        :disabled="!hasFiles || isBusy"
        :loading="simplifyingAll"
        @click="emit('simplify-all')"
      >
        <template #icon>
          <WandSparkles :size="14" />
        </template>
        {{ simplifyingAll ? "Simplifying..." : "Simplify All" }}
      </BaseButton>
    </template>
  </BatchControlsCard>
</template>
