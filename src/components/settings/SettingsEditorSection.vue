<script setup>
import { Code2 } from "lucide-vue-next";
import SettingsSectionCard from "./SettingsSectionCard.vue";

defineProps({
  editor: {
    type: Object,
    required: true,
  },
});
</script>

<template>
  <SettingsSectionCard
    id="editor"
    :icon="Code2"
    title="Editor"
    description="Configure your code editing preferences."
  >
    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Font size</p>
        <p class="mt-1 text-xs text-zinc-500">Default editor font size.</p>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="h-8 w-8 border border-zinc-200 text-zinc-600 hover:bg-zinc-50"
          @click="editor.fontSize = Math.max(10, editor.fontSize - 1)"
        >
          −
        </button>

        <span class="w-8 text-center font-mono text-sm">
          {{ editor.fontSize }}
        </span>

        <button
          type="button"
          class="h-8 w-8 border border-zinc-200 text-zinc-600 hover:bg-zinc-50"
          @click="editor.fontSize = Math.min(24, editor.fontSize + 1)"
        >
          +
        </button>
      </div>
    </div>

    <div class="h-px bg-zinc-100" />

    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Tab size</p>
        <p class="mt-1 text-xs text-zinc-500">
          Number of spaces per indentation.
        </p>
      </div>

      <select
        v-model.number="editor.tabSize"
        class="w-40 border border-zinc-200 bg-white px-3 py-2 text-sm outline-none focus:border-violet-500"
      >
        <option :value="2">2 spaces</option>
        <option :value="4">4 spaces</option>
        <option :value="8">8 spaces</option>
      </select>
    </div>

    <div class="h-px bg-zinc-100" />

    <label class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Word wrap</p>
        <p class="mt-1 text-xs text-zinc-500">
          Wrap long lines inside the editor.
        </p>
      </div>

      <input
        v-model="editor.wordWrap"
        type="checkbox"
        class="h-4 w-4 accent-violet-600"
      />
    </label>

    <div class="h-px bg-zinc-100" />

    <label class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Minimap</p>
        <p class="mt-1 text-xs text-zinc-500">
          Show a miniature overview of the source code.
        </p>
      </div>

      <input
        v-model="editor.minimap"
        type="checkbox"
        class="h-4 w-4 accent-violet-600"
      />
    </label>
  </SettingsSectionCard>
</template>
