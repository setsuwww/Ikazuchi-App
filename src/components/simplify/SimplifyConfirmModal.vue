<script setup>
import { CircleAlert, FolderOpen, WandSparkles } from "lucide-vue-next";

defineProps({
  open: {
    type: Boolean,
    default: false,
  },
  fileCount: {
    type: Number,
    default: 0,
  },
  sourceRoot: {
    type: String,
    default: "",
  },
  outputDir: {
    type: String,
    default: "",
  },
});

const emit = defineEmits(["cancel", "confirm"]);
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
      <div
        v-if="open"
        class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-sm"
        @click.self="emit('cancel')"
        @keydown.esc="emit('cancel')"
      >
        <div
          class="w-full max-w-xl rounded-xs border border-neutral-300 bg-white p-6 shadow-xl"
          role="dialog"
          aria-modal="true"
          aria-labelledby="simplification-confirm-title"
        >
          <div class="mb-5 flex items-start gap-3">
            <div
              class="flex size-10 shrink-0 items-center justify-center rounded-xs bg-amber-50 text-amber-600"
            >
              <FolderOpen :size="20" />
            </div>

            <div>
              <h2
                id="simplification-confirm-title"
                class="text-base font-semibold text-neutral-900"
              >
                Confirm simplification export
              </h2>
              <p class="mt-1 text-sm text-neutral-500">
                Review the operation before writing output files.
              </p>
            </div>
          </div>

          <div class="space-y-4">
            <div
              class="rounded-xs border border-neutral-200 bg-neutral-50 p-3"
            >
              <p
                class="mb-2 text-xs font-medium uppercase tracking-wide text-neutral-500"
              >
                Operation details
              </p>

              <div class="space-y-3 text-sm">
                <div class="flex items-start justify-between gap-4">
                  <span class="shrink-0 text-neutral-500">Files</span>
                  <span class="text-right font-medium text-neutral-900">
                    {{ fileCount }} file(s)
                  </span>
                </div>

                <div class="flex items-start justify-between gap-4">
                  <span class="shrink-0 text-neutral-500">Output mode</span>
                  <span class="text-right font-medium text-neutral-900">
                    {{
                      sourceRoot
                        ? "Preserve folder structure"
                        : "Output directory"
                    }}
                  </span>
                </div>

                <div
                  v-if="outputDir"
                  class="border-t border-neutral-200 pt-3"
                >
                  <p class="mb-1 text-xs text-neutral-500">Output location</p>
                  <p class="break-all font-mono text-xs text-neutral-800">
                    {{ outputDir }}
                  </p>
                </div>
              </div>
            </div>

            <div
              class="flex gap-3 rounded-xs border border-amber-200 bg-amber-50 p-3"
            >
              <CircleAlert
                :size="18"
                class="mt-0.5 shrink-0 text-amber-600"
              />

              <div class="text-xs leading-relaxed text-amber-800">
                <p class="font-semibold">Please review before proceeding.</p>
                <ul class="mt-2 list-inside list-disc space-y-1">
                  <li>
                    Output directory will be created if it does not exist.
                  </li>
                  <li>If the directory already exists, it will be used.</li>
                  <li>Existing source files will not be modified.</li>
                </ul>
              </div>
            </div>
          </div>

          <div class="mt-6 flex justify-end gap-2">
            <button
              type="button"
              class="rounded-xs border border-neutral-200 px-4 py-2 text-sm font-medium text-neutral-700 transition hover:bg-neutral-100"
              @click="emit('cancel')"
            >
              Cancel
            </button>

            <button
              type="button"
              class="inline-flex items-center gap-2 rounded-xs bg-amber-600 px-4 py-2 text-sm font-medium text-white transition hover:bg-amber-700"
              @click="emit('confirm')"
            >
              <WandSparkles :size="15" />
              Confirm & Apply All
            </button>
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>
