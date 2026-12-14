<script setup>
import { FileCode2, X, Trash2 } from "lucide-vue-next";
import { getFileName, getFileExtension } from "../../lib/optimizer/formatter.js";

defineProps({
    files: {
        type: Array,
        default: () => [],
    },
});

const emit = defineEmits(["remove", "clear"]);
</script>

<template>
    <section class="rounded-xl border border-neutral-200 bg-white">
        <div class="flex items-center justify-between border-b border-neutral-100 px-5 py-4">
            <div>
                <h2 class="text-sm font-semibold text-neutral-900">
                    File Queue
                </h2>

                <p class="mt-1 text-xs text-neutral-500">
                    {{ files.length }} files selected
                </p>
            </div>

            <button
                v-if="files.length"
                type="button"
                @click="emit('clear')"
                class="flex items-center gap-1.5 text-xs font-medium text-neutral-500 transition hover:text-red-600"
            >
                <Trash2 :size="14" />
                Clear All
            </button>
        </div>

        <div
            v-if="files.length"
            class="max-h-80 divide-y divide-neutral-100 overflow-y-auto"
        >
            <div
                v-for="(path, index) in files"
                :key="path"
                class="flex items-center gap-3 px-5 py-3 transition hover:bg-neutral-50"
            >
                <div class="flex h-9 w-9 shrink-0 items-center justify-center rounded-lg bg-neutral-100 text-neutral-500">
                    <FileCode2 :size="17" />
                </div>

                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-medium text-neutral-800">
                        {{ getFileName(path) }}
                    </p>

                    <p class="mt-1 truncate text-xs text-neutral-400">
                        {{ path }}
                    </p>
                </div>

                <span class="shrink-0 rounded-md bg-neutral-100 px-2 py-1 text-[10px] font-semibold uppercase text-neutral-500">
                    {{ getFileExtension(path) || "FILE" }}
                </span>

                <button
                    type="button"
                    @click="emit('remove', path)"
                    class="flex h-7 w-7 shrink-0 items-center justify-center rounded-md text-neutral-400 transition hover:bg-red-50 hover:text-red-600"
                    :aria-label="`Remove ${getFileName(path)}`"
                >
                    <X :size="15" />
                </button>
            </div>
        </div>

        <div
            v-else
            class="flex flex-col items-center justify-center px-5 py-12 text-center"
        >
            <FileCode2
                :size="28"
                class="text-neutral-300"
            />

            <p class="mt-3 text-sm font-medium text-neutral-600">
                No files selected
            </p>

            <p class="mt-1 text-xs text-neutral-400">
                Select files or a folder to get started.
            </p>
        </div>
    </section>
</template>
