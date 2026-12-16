<script setup>
import { FolderCheck } from "lucide-vue-next";
import BaseCard from "../ui/BaseCard.vue";

defineProps({
  outputDir: {
    type: String,
    default: "",
  },
  sourceRoot: {
    type: String,
    default: "",
  },
  description: {
    type: String,
    default:
      "Original files remain unchanged. Output files are saved into a separate directory.",
  },
  fileModeLabel: {
    type: String,
    default: "File mode · Save processed files in a separate directory",
  },
  folderModeLabel: {
    type: String,
    default: "Folder mode · Preserve nested directory structure",
  },
});
</script>

<template>
  <BaseCard padded>
    <div class="flex items-start gap-3">
      <div
        class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-lime-50 text-lime-600"
      >
        <FolderCheck :size="17" />
      </div>

      <div class="min-w-0 flex-1">
        <h2 class="text-sm font-semibold text-zinc-900">Output location</h2>
        <p class="mt-1 text-xs leading-5 text-zinc-500">
          {{ description }}
        </p>

        <div
          v-if="outputDir"
          class="mt-3 break-all rounded-full bg-zinc-100 px-3 py-2.5 font-mono text-xs text-zinc-600"
        >
          {{ outputDir }}
        </div>

        <p v-else class="mt-3 text-xs text-zinc-400">
          Output location will be determined after selecting source files.
        </p>

        <p class="mt-2 text-[11px] text-zinc-400">
          {{ sourceRoot ? folderModeLabel : fileModeLabel }}
        </p>
      </div>
    </div>
  </BaseCard>
</template>
