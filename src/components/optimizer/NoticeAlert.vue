<script setup>
import { AlertCircle, CheckCircle2 } from "lucide-vue-next";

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
    class="flex items-center gap-3 rounded-xs border p-4"
    :class="type === 'error'
      ? 'border-l-4 border-0 border-red-300 bg-red-500/10'
      : 'border-l-4 border-0 border-emerald-300 bg-emerald-500/10'"
  >

    <div>
      <p
        class="text-sm font-medium"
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
