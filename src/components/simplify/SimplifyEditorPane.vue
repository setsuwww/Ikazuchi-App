
<script setup>
import IDEContent from "../shared/IDE-Content.vue";

defineProps({
  title: {
    type: String,
    default: "Source",
  },
  modelValue: {
    type: String,
    default: "",
  },
  language: {
    type: String,
    default: "javascript",
  },
  readonly: {
    type: Boolean,
    default: false,
  },
  placeholder: {
    type: String,
    default: "Insert a source file to start...",
  },
});

const emit = defineEmits(["update:modelValue", "change"]);
</script>

<template>
  <section class="flex min-h-0 flex-col overflow-hidden border border-zinc-200 bg-white">
    <header class="flex h-10 shrink-0 items-center justify-between border-b border-zinc-200 bg-zinc-50 px-3">
      <span class="text-xs font-semibold text-zinc-700">
        {{ title }}
      </span>

      <span class="text-[10px] uppercase tracking-wide text-zinc-400">
        {{ language }}
      </span>
    </header>

    <div class="min-h-0 flex-1 overflow-hidden">
      <IDEContent
        :model-value="modelValue"
        :language="language"
        :readonly="readonly"
        :placeholder="placeholder"
        :font-size="13"
        :tab-size="2"
        :line-wrapping="false"
        @update:model-value="emit('update:modelValue', $event)"
        @change="emit('change', $event)"
      />
    </div>
  </section>
</template>
