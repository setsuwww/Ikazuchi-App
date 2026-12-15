<script setup>
defineProps({
  title: {
    type: String,
    default: "Optimization tip",
  },
  message: {
    type: String,
    default: "Minification removes unnecessary characters from source code while preserving its intended functionality.",
  },
});
</script>

<template>
  <section class="rounded-lg border border-violet-200/40 bg-violet-50/50 p-4">
    <div class="flex items-center gap-2 text-violet-700">
      <p class="text-xs font-semibold">{{ title }}</p>
    </div>

    <p class="mt-2 text-xs leading-5 text-violet-700/80">
      {{ message }}
    </p>
  </section>
</template>
