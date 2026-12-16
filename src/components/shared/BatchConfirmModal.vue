<script setup>
import { CircleAlert, FolderOpen, Zap } from "lucide-vue-next";
import BaseModal from "../ui/BaseModal.vue";
import BaseButton from "../ui/BaseButton.vue";

defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  title: {
    type: String,
    default: "Confirm operation",
  },
  subtitle: {
    type: String,
    default: "Review the operation before continuing.",
  },
  confirmLabel: {
    type: String,
    default: "Confirm",
  },
  confirmIcon: {
    type: [Object, Function],
    default: Zap,
  },
  fileCount: {
    type: Number,
    default: 0,
  },
  sourceRoot: {
    type: String,
    default: "",
  },
  outputDir: {
    type: String,
    default: "",
  },
});

const emit = defineEmits(["cancel", "confirm"]);
</script>

<template>
  <BaseModal
    :open="open"
    max-width="xl"
    rounded="xs"
    labelled-by="batch-confirm-modal-title"
    @close="emit('cancel')"
  >
    <div class="mb-5 flex items-start gap-3">
      <div
        v-once
        class="flex size-10 shrink-0 items-center justify-center rounded-xs bg-amber-50 text-amber-600"
      >
        <FolderOpen :size="20" />
      </div>

      <div>
        <h2
          id="batch-confirm-modal-title"
          class="text-base font-semibold text-neutral-900"
        >
          {{ title }}
        </h2>
        <p class="mt-1 text-sm text-neutral-500">
          {{ subtitle }}
        </p>
      </div>
    </div>

    <div class="space-y-4">
      <div class="rounded-xs border border-neutral-200 bg-neutral-50 p-3">
        <p
          v-once
          class="mb-2 text-xs font-medium uppercase tracking-wide text-neutral-500"
        >
          Operation details
        </p>

        <div class="space-y-3 text-sm">
          <div class="flex items-start justify-between gap-4">
            <span v-once class="shrink-0 text-neutral-500">Files</span>
            <span class="text-right font-medium text-neutral-900">
              {{ fileCount }} file(s)
            </span>
          </div>

          <div class="flex items-start justify-between gap-4">
            <span v-once class="shrink-0 text-neutral-500">Output mode</span>
            <span class="text-right font-medium text-neutral-900">
              {{
                sourceRoot ? "Preserve folder structure" : "Output directory"
              }}
            </span>
          </div>

          <div v-if="outputDir" class="border-t border-neutral-200 pt-3">
            <p v-once class="mb-1 text-xs text-neutral-500">Output location</p>
            <p class="break-all font-mono text-xs text-neutral-800">
              {{ outputDir }}
            </p>
          </div>
        </div>
      </div>

      <div
        v-once
        class="flex gap-3 rounded-xs border border-amber-200 bg-amber-50 p-3"
      >
        <CircleAlert :size="18" class="mt-0.5 shrink-0 text-amber-600" />

        <div class="text-xs leading-relaxed text-amber-800">
          <p class="font-semibold">Please review before proceeding.</p>
          <ul class="mt-2 list-inside list-disc space-y-1">
            <li>Output directory will be created if it does not exist.</li>
            <li>If the directory already exists, it will be used.</li>
            <li>Existing source files will not be modified.</li>
          </ul>
        </div>
      </div>
    </div>

    <div class="mt-6 flex justify-end gap-2">
      <BaseButton variant="outline" rounded="xs" @click="emit('cancel')">
        Cancel
      </BaseButton>

      <BaseButton variant="amber" rounded="xs" @click="emit('confirm')">
        <template #icon>
          <component :is="confirmIcon" :size="15" />
        </template>
        {{ confirmLabel }}
      </BaseButton>
    </div>
  </BaseModal>
</template>
