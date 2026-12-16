<script setup>
import { Cpu } from "lucide-vue-next";
import SettingsSectionCard from "./SettingsSectionCard.vue";

defineProps({
  processing: {
    type: Object,
    required: true,
  },
});
</script>

<template>
  <SettingsSectionCard
    id="processing"
    :icon="Cpu"
    title="Processing"
    description="Control how Ikazuchi processes your files."
  >
    <label class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Preserve original files</p>
        <p class="mt-1 text-xs text-zinc-500">
          Keep the source file unchanged during optimization.
        </p>
      </div>

      <input
        v-model="processing.preserveOriginal"
        type="checkbox"
        class="h-4 w-4 accent-violet-600"
      />
    </label>

    <div class="h-px bg-zinc-100" />

    <label class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Create backup</p>
        <p class="mt-1 text-xs text-zinc-500">
          Create a backup before overwriting an existing file.
        </p>
      </div>

      <input
        v-model="processing.createBackup"
        type="checkbox"
        class="h-4 w-4 accent-violet-600"
      />
    </label>

    <div class="h-px bg-zinc-100" />

    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Maximum file size</p>
        <p class="mt-1 text-xs text-zinc-500">
          Maximum file size allowed for processing.
        </p>
      </div>

      <div class="flex items-center gap-2">
        <input
          v-model.number="processing.maxFileSize"
          type="number"
          min="1"
          max="500"
          class="w-20 border border-zinc-200 px-3 py-2 text-right font-mono text-sm outline-none focus:border-violet-500"
        />
        <span class="text-xs text-zinc-500">MB</span>
      </div>
    </div>
  </SettingsSectionCard>
</template>
