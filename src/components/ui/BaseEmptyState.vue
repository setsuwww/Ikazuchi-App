<script setup>
defineProps({
  icon: {
    type: [Object, Function],
    required: true,
  },
  title: {
    type: String,
    required: true,
  },
  description: {
    type: String,
    default: "",
  },
  dashed: {
    type: Boolean,
    default: false,
  },
  minHeight: {
    type: String,
    default: "md",
  },
});

defineSlots();
</script>

<template>
  <div
    class="flex flex-col items-center justify-center px-6 text-center"
    :class="[
      dashed ? 'border border-dashed border-zinc-300 bg-white' : '',
      minHeight === 'lg' ? 'min-h-64' : minHeight === 'sm' ? 'py-10' : 'min-h-47.5',
    ]"
  >
    <div
      class="flex h-10 w-10 items-center justify-center rounded-full bg-zinc-100 text-zinc-400"
    >
      <component :is="icon" :size="20" />
    </div>

    <p class="mt-3 text-sm font-medium text-zinc-700">
      {{ title }}
    </p>

    <p v-if="description" class="mt-1 max-w-sm text-xs leading-5 text-zinc-400">
      {{ description }}
    </p>

    <slot />
  </div>
</template>
