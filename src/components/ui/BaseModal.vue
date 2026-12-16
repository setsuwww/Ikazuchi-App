<script setup>
import { computed } from "vue";

const props = defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  maxWidth: {
    type: String,
    default: "md",
  },
  labelledBy: {
    type: String,
    default: "",
  },
  rounded: {
    type: String,
    default: "lg",
  },
  closeOnBackdrop: {
    type: Boolean,
    default: true,
  },
});

const emit = defineEmits(["close"]);

defineSlots();

const widthClass = computed(() => {
  switch (props.maxWidth) {
    case "lg":
      return "max-w-lg";
    case "xl":
      return "max-w-xl";
    default:
      return "max-w-md";
  }
});

const roundedClass = computed(() =>
  props.rounded === "xs"
    ? "rounded-xs border-neutral-300"
    : "rounded-lg border-zinc-200",
);

function handleBackdropClick() {
  if (props.closeOnBackdrop) {
    emit("close");
  }
}
</script>

<template>
  <Teleport to="body">
    <Transition
      enter-active-class="transition duration-200 ease-out"
      enter-from-class="opacity-0"
      enter-to-class="opacity-100"
      leave-active-class="transition duration-150 ease-in"
      leave-from-class="opacity-100"
      leave-to-class="opacity-0"
    >
      <!-- v-show menjaga DOM modal tetap ter-cache saat dibuka/tutup berulang -->
      <div
        v-show="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-sm"
        @click.self="handleBackdropClick"
        @keydown.esc="emit('close')"
      >
        <div
          class="w-full border bg-white p-6 shadow-xl"
          :class="[widthClass, roundedClass]"
          role="dialog"
          aria-modal="true"
          :aria-labelledby="labelledBy || undefined"
        >
          <slot />
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
