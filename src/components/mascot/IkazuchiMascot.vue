<script setup>
import { computed } from "vue";
import Idlepose from "./Idlepose.vue";
import Garukgarukpose from "./Garukgarukpose.vue";
import Sleeppose from "./Sleeppose.vue";

const props = defineProps({
  pose: {
    type: String,
    default: "idle",
    validator: (value) => ["idle", "scratch", "sleep"].includes(value),
  },
  size: {
    type: String,
    default: "md", // 'sm' | 'md' | 'lg'
  },
});

const POSE_COMPONENTS = {
  idle: Idlepose,
  scratch: Garukgarukpose,
  sleep: Sleeppose,
};

const activeComponent = computed(
  () => POSE_COMPONENTS[props.pose] || Idlepose
);

const sizeClass = computed(() => {
  if (props.size === "sm") return "h-16 w-16";
  if (props.size === "lg") return "h-24 w-24";
  return "h-20 w-20";
});
</script>

<template>
  <div
    :class="sizeClass"
    class="relative inline-flex shrink-0 items-center justify-center select-none"
  >
    <Transition name="mascot-fade" mode="out-in">
      <component :is="activeComponent" :key="props.pose" />
    </Transition>
  </div>
</template>

<style scoped>
.mascot-fade-enter-active,
.mascot-fade-leave-active {
  transition: opacity 0.22s ease;
}

.mascot-fade-enter-from,
.mascot-fade-leave-to {
  opacity: 0;
}

@media (prefers-reduced-motion: reduce) {
  .mascot-fade-enter-active,
  .mascot-fade-leave-active {
    transition: none;
  }
}
</style>
