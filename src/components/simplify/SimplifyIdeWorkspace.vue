<script setup>
import { ref } from "vue";
import { Check, ChevronLeft, ChevronRight, FileCode2, LoaderCircle, RotateCcw, WandSparkles, X } from "lucide-vue-next";
import SimplifyEditorPane from "./SimplifyEditorPane.vue";

defineProps({
    files: {
        type: Array,
        default: () => [],
    },
    activeFile: {
        type: Object,
        default: null,
    },
    activeId: {
        type: String,
        default: "",
    },
    canSimplify: {
        type: Boolean,
        default: false,
    },
    loading: {
        type: Boolean,
        default: false,
    },
    disabled: {
        type: Boolean,
        default: false,
    },
});

const emit = defineEmits([
    "select",
    "remove",
    "update:source",
    "update:simplified",
    "reset",
    "simplify",
    "apply",
]);

const tabStripRef = ref(null);

function scrollTabs(direction) {
    if (!tabStripRef.value) return;
    tabStripRef.value.scrollBy({
        left: direction * 220,
        behavior: "smooth",
    });
}
</script>

<template>
    <section class="overflow-hidden rounded-lg border border-zinc-200 bg-white">
        <!-- Header -->
        <div
            class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-4"
        >
            <div class="flex items-center gap-2.5">
                <div>
                    <h2 class="text-sm font-semibold text-zinc-900">
                        Code Comparison
                    </h2>
                    <p class="mt-0.5 text-xs text-zinc-500">
                        Compare, edit, and apply simplified code directly
                        without manual copy-paste.
                    </p>
                </div>
            </div>

            <span
                class="rounded-full border border-zinc-200 px-2.5 py-1 text-xs text-zinc-600"
            >
                {{ files.length }} tabs
            </span>
        </div>

        <!-- Scrollable IDE Tabs with Left/Right Controls -->
        <div
            v-if="files.length"
            class="flex items-center gap-2 border-b border-zinc-100 bg-white px-4 py-3"
        >
            <button
                type="button"
                class="flex size-8 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-zinc-100 hover:text-zinc-800"
                aria-label="Scroll tabs left"
                @click="scrollTabs(-1)"
            >
                <ChevronLeft :size="15" />
            </button>

            <div
                ref="tabStripRef"
                class="flex flex-1 items-center gap-1 overflow-x-auto rounded-full bg-zinc-100 p-1 scroll-smooth [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
            >
                <div
                    v-for="file in files"
                    :key="file.id"
                    class="group flex h-8 shrink-0 cursor-pointer items-center gap-2 rounded-full px-3 text-xs transition-all duration-200"
                    :class="
                        file.id === activeId
                            ? 'bg-white font-medium text-zinc-900 shadow-sm ring-1 ring-zinc-200/70'
                            : 'text-zinc-500 hover:bg-white/60 hover:text-zinc-800'
                    "
                    @click="emit('select', file.id)"
                >
                    <span
                        class="h-1.5 w-1.5 rounded-full"
                        :class="{
                            'bg-emerald-500': file.status === 'simplified',
                            'bg-violet-600': file.status === 'applied',
                            'bg-red-500': file.status === 'error',
                            'bg-zinc-300':
                                file.status === 'idle' ||
                                file.status === 'simplifying',
                        }"
                    />

                    <span class="max-w-36 truncate">{{ file.name }}</span>

                    <button
                        type="button"
                        :disabled="disabled"
                        class="rounded-full p-0.5 text-zinc-400 transition hover:bg-red-500 hover:text-red-50"
                        aria-label="Close tab"
                        @click.stop="emit('remove', file)"
                    >
                        <X :size="12" />
                    </button>
                </div>
            </div>

            <button
                type="button"
                class="flex size-8 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-zinc-100 hover:text-zinc-800"
                aria-label="Scroll tabs right"
                @click="scrollTabs(1)"
            >
                <ChevronRight :size="15" />
            </button>
        </div>

        <!-- Empty State -->
        <div
            v-if="!activeFile"
            class="flex min-h-80 flex-col items-center justify-center px-6 text-center"
        >
            <div
                class="flex h-11 w-11 items-center justify-center rounded-xs border border-zinc-200 bg-zinc-50 text-violet-600"
            >
                <FileCode2 :size="21" />
            </div>
            <p class="mt-3 text-sm font-medium text-zinc-800">
                No source file selected
            </p>
            <p class="mt-1 max-w-sm text-xs leading-5 text-zinc-500">
                Add files to the queue above to compare original and simplified
                code side by side.
            </p>
        </div>

        <!-- Editor Workspace -->
        <template v-else>
            <div
                class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-100 px-5 py-3"
            >
                <div class="min-w-0">
                    <p class="truncate text-xs font-semibold text-zinc-800">
                        {{ activeFile.name }}
                    </p>
                    <p class="mt-0.5 text-[11px] text-zinc-400">
                        {{ activeFile.language }} ·
                        {{
                            activeFile.modified
                                ? "Modified in workspace"
                                : "Original source"
                        }}
                    </p>
                </div>

                <div class="flex flex-wrap items-center gap-2">
                    <button
                        type="button"
                        :disabled="!activeFile.modified || disabled"
                        class="button-outline inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-medium"
                        @click="emit('reset')"
                    >
                        <RotateCcw :size="13" />
                        Reset
                    </button>

                    <button
                        type="button"
                        :disabled="!activeFile.simplifiedContent || disabled"
                        class="button-outline inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-medium"
                        @click="emit('apply')"
                    >
                        <Check :size="13" />
                        Apply
                    </button>

                    <button
                        type="button"
                        :disabled="
                            loading ||
                            disabled ||
                            !activeFile.content.trim() ||
                            !canSimplify
                        "
                        class="button-primary inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-medium"
                        @click="emit('simplify')"
                    >
                        <LoaderCircle
                            v-if="loading"
                            :size="13"
                            class="animate-spin"
                        />
                        <WandSparkles v-else :size="13" />
                        Simplify
                    </button>
                </div>
            </div>

            <div
                class="grid min-w-0 grid-cols-1 gap-px bg-zinc-200 xl:grid-cols-2"
            >
                <SimplifyEditorPane
                    title="Original source"
                    :model-value="activeFile.content"
                    :language="activeFile.language"
                    :readonly="false"
                    placeholder="Your source code..."
                    @update:model-value="emit('update:source', $event)"
                />

                <SimplifyEditorPane
                    title="Simplified output (editable)"
                    :model-value="activeFile.simplifiedContent"
                    :language="activeFile.language"
                    :readonly="false"
                    placeholder="Click 'Simplify' or 'Simplify All' to generate output..."
                    @update:model-value="emit('update:simplified', $event)"
                />
            </div>
        </template>
    </section>
</template>
