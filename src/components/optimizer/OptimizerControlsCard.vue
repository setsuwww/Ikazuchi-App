<script setup>
import { Ban, Play } from "lucide-vue-next";
import BatchControlsCard from "../shared/BatchControlsCard.vue";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  canStart: {
    type: Boolean,
    default: false,
  },
  processing: {
    type: Boolean,
    default: false,
  },
  cancelling: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["start", "cancel"]);
</script>

<template>
  <BatchControlsCard
    title="Minify & Optimize"
    description="Process all selected files using the local Rust engine."
  >
    <template #actions>
      <BaseButton
        v-if="processing"
        variant="outline"
        rounded="xs"
        :disabled="cancelling"
        @click="emit('cancel')"
      >
        <template #icon>
          <Ban :size="14" />
        </template>
        {{ cancelling ? "Cancelling..." : "Cancel" }}
      </BaseButton>

      <BaseButton
        variant="primary"
        :disabled="!canStart"
        :loading="processing"
        @click="emit('start')"
      >
        <template #icon>
          <Play :size="14" />
        </template>
        {{ processing ? "Processing..." : "Start Optimization" }}
      </BaseButton>
    </template>
  </BatchControlsCard>
</template>
