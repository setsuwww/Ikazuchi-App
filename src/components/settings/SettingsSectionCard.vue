<script setup>
defineProps({
  id: {
    type: String,
    default: "",
  },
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
});

defineSlots();
</script>

<template>
  <section :id="id || undefined" class="border border-zinc-200 bg-white">
    <div class="flex items-start gap-3 border-b border-zinc-200 px-6 py-5">
      <component :is="icon" :size="19" class="mt-0.5 text-violet-600" />

      <div>
        <h2 class="text-sm font-semibold text-zinc-900">{{ title }}</h2>
        <p v-if="description" class="mt-1 text-xs text-zinc-500">
          {{ description }}
        </p>
      </div>
    </div>

    <div class="space-y-5 px-6 py-5">
      <slot />
    </div>
  </section>
</template>
