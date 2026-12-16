<script setup>
import { CheckCircle2, CircleAlert } from "lucide-vue-next";

defineProps({
  type: {
    type: String,
    default: "success",
  },
  title: {
    type: String,
    required: true,
  },
  message: {
    type: String,
    default: "",
  },
});
</script>

<template>
  <div
    class="flex items-start gap-3 rounded-lg border p-4"
    :class="
      type === 'error'
        ? 'border-red-200 bg-red-50'
        : 'border-emerald-200 bg-emerald-50'
    "
  >
    <CircleAlert
      v-if="type === 'error'"
      :size="17"
      class="mt-0.5 shrink-0 text-red-600"
    />
    <CheckCircle2
      v-else
      :size="17"
      class="mt-0.5 shrink-0 text-emerald-600"
    />

    <div class="min-w-0">
      <p
        class="text-xs font-semibold"
        :class="type === 'error' ? 'text-red-800' : 'text-emerald-800'"
      >
        {{ title }}
      </p>

      <p
        v-if="message"
        class="mt-1 whitespace-pre-wrap text-xs"
        :class="type === 'error' ? 'text-red-700' : 'text-emerald-700'"
      >
        {{ message }}
      </p>
    </div>
  </div>
</template>
