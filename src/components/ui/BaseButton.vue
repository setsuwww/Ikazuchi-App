<script setup>
import { computed } from "vue";
import { LoaderCircle } from "lucide-vue-next";

const props = defineProps({
  variant: {
    type: String,
    default: "outline",
  },
  size: {
    type: String,
    default: "md",
  },
  type: {
    type: String,
    default: "button",
  },
  disabled: {
    type: Boolean,
    default: false,
  },
  loading: {
    type: Boolean,
    default: false,
  },
  rounded: {
    type: String,
    default: "full",
  },
});

const emit = defineEmits(["click"]);

defineSlots();

const variantClass = computed(() => {
  switch (props.variant) {
    case "primary":
      return "button-primary";
    case "danger":
      return "border border-red-600 bg-red-600 text-white transition hover:bg-red-700 disabled:cursor-not-allowed disabled:opacity-50";
    case "amber":
      return "bg-amber-600 text-white transition hover:bg-amber-700 disabled:cursor-not-allowed disabled:opacity-50";
    case "ghost":
      return "border border-transparent bg-transparent text-zinc-500 transition hover:bg-red-50 hover:text-red-600 disabled:cursor-not-allowed disabled:opacity-40";
    default:
      return "button-outline";
  }
});

const sizeClass = computed(() => {
  switch (props.size) {
    case "xs":
      return "h-7 px-2.5 text-[11px] gap-1.5";
    case "sm":
      return "h-8 px-3 text-xs gap-1.5";
    default:
      return "h-9 px-4 text-xs gap-2";
  }
});

const roundedClass = computed(() => {
  if (props.rounded === "xs") return "rounded-xs";
  if (props.rounded === "md") return "rounded-md";
  return "rounded-full";
});
</script>

<template>
  <button
    :type="type"
    :disabled="disabled || loading"
    class="inline-flex shrink-0 items-center justify-center font-medium"
    :class="[variantClass, sizeClass, roundedClass]"
    @click="emit('click', $event)"
  >
    <LoaderCircle v-if="loading" :size="14" class="animate-spin" />
    <slot v-else name="icon" />
    <slot />
  </button>
</template>
