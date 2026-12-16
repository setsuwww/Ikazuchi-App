<script setup>
import { computed } from "vue";

const props = defineProps({
  variant: {
    type: String,
    default: "neutral",
  },
  uppercase: {
    type: Boolean,
    default: false,
  },
  bordered: {
    type: Boolean,
    default: false,
  },
  mono: {
    type: Boolean,
    default: false,
  },
});

defineSlots();

const variantClass = computed(() => {
  switch (props.variant) {
    case "accent":
      return props.bordered
        ? "border border-violet-200 bg-violet-50 text-violet-700"
        : "bg-violet-50 text-violet-700";
    case "success":
      return props.bordered
        ? "border border-emerald-200 bg-emerald-50 text-emerald-700"
        : "bg-emerald-50 text-emerald-700";
    case "warning":
      return props.bordered
        ? "border border-amber-200 bg-amber-50 text-amber-700"
        : "bg-amber-50 text-amber-700";
    case "danger":
      return props.bordered
        ? "border border-rose-200 bg-rose-50 text-rose-700"
        : "bg-rose-50 text-rose-700";
    case "info":
      return props.bordered
        ? "border border-sky-200 bg-sky-50 text-sky-700"
        : "bg-sky-50 text-sky-700";
    default:
      return props.bordered
        ? "border border-zinc-200 bg-white text-zinc-600"
        : "bg-zinc-100 text-zinc-500";
  }
});
</script>

<template>
  <span
    class="inline-flex shrink-0 items-center gap-1.5 rounded-full px-2.5 py-0.5 text-[10px] font-medium"
    :class="[
      variantClass,
      uppercase ? 'uppercase tracking-wide' : '',
      mono ? 'font-mono tabular-nums' : '',
    ]"
  >
    <slot />
  </span>
</template>
