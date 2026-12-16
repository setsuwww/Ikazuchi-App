<script setup>
import { computed } from "vue";

const props = defineProps({
  title: {
    type: String,
    default: "",
  },
  subtitle: {
    type: String,
    default: "",
  },
  overflowHidden: {
    type: Boolean,
    default: false,
  },
  padded: {
    type: Boolean,
    default: false,
  },
  shadow: {
    type: Boolean,
    default: false,
  },
});

const slots = defineSlots();

const hasHeader = computed(
  () => Boolean(props.title || props.subtitle || slots.header || slots["header-right"]),
);
</script>

<template>
  <section
    class="rounded-lg border border-zinc-200 bg-white"
    :class="[
      overflowHidden ? 'overflow-hidden' : '',
      shadow ? 'shadow-xs' : '',
      padded ? 'p-5' : '',
    ]"
  >
    <div
      v-if="hasHeader && !padded"
      class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
    >
      <slot name="header">
        <div>
          <h2 v-if="title" class="text-sm font-semibold text-zinc-900">
            {{ title }}
          </h2>
          <p v-if="subtitle" class="mt-1 text-xs text-zinc-500">
            {{ subtitle }}
          </p>
        </div>
      </slot>

      <slot name="header-right" />
    </div>

    <slot />
  </section>
</template>
