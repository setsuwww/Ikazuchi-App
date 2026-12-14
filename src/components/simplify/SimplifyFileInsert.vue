<script setup>
import { ref } from "vue";
import { UploadCloud, FilePlus2 } from "lucide-vue-next";

defineProps({
  loading: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["select", "drop"]);

const dragging = ref(false);

function handleDrop(event) {
  dragging.value = false;
  emit("drop", Array.from(event.dataTransfer?.files ?? []));
}
</script>

<template>
  <section
    class="border border-dashed p-6 text-center transition-colors"
    :class="
      dragging
        ? 'border-violet-500 bg-violet-50'
        : 'border-zinc-300 bg-white hover:border-violet-300'
    "
    @dragenter.prevent="dragging = true"
    @dragover.prevent="dragging = true"
    @dragleave.prevent="dragging = false"
    @drop.prevent="handleDrop"
  >
    <div class="mx-auto flex size-10 items-center justify-center rounded-md bg-violet-50 text-violet-600">
      <UploadCloud :size="20" />
    </div>

    <h3 class="mt-3 text-sm font-semibold text-zinc-800">
      Insert your source files
    </h3>

    <p class="mt-1 text-xs text-zinc-500">
      Drag and drop files here, or browse from your computer.
    </p>

    <button
      type="button"
      :disabled="loading"
      class="mt-4 inline-flex items-center gap-2 border border-zinc-200 bg-white px-3.5 py-2 text-xs font-medium text-zinc-700 transition-colors hover:border-violet-300 hover:text-violet-700 disabled:cursor-not-allowed disabled:opacity-50"
      @click="emit('select')"
    >
      <FilePlus2 :size="15" />
      Insert Files
    </button>

    <p v-if="loading" class="mt-3 text-xs text-violet-600">
      Reading files...
    </p>
  </section>
</template>
