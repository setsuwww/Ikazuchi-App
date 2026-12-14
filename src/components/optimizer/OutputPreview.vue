
<script setup>
import { computed, ref, watch } from "vue";
import {
    Copy,
    Check,
    CheckCircle2,
} from "lucide-vue-next";

import IDE_Content from "../shared/IDE-Content.vue";

const props = defineProps({
    output: {
        type: String,
        default: "",
    },
    format: {
        type: String,
        default: "",
    },
});

const copied = ref(false);

const characterCount = computed(() => {
    return props.output.length.toLocaleString();
});

watch(
    () => props.output,
    () => {
        copied.value = false;
    },
);

async function copyOutput() {
    try {
        await navigator.clipboard.writeText(props.output);
        copied.value = true;

        setTimeout(() => {
            copied.value = false;
        }, 2000);
    } catch (error) {
        copied.value = false;
        console.error("Failed to copy output:", error);
    }
}
</script>

<template>
    <section class="overflow-hidden rounded-xs border border-zinc-200 bg-white">
        <!-- Header -->
        <div
            class="flex flex-wrap items-center justify-between gap-3 border-b border-zinc-200 px-5 py-4"
        >
            <div>
                <div class="flex items-center gap-2">
                    <h3 class="text-sm font-semibold text-zinc-900">
                        Optimized output
                    </h3>

                    <span
                        class="rounded-xs border border-zinc-200 bg-zinc-50 px-2 py-0.5 text-[10px] font-medium text-zinc-600"
                    >
                        {{ format.toUpperCase() }}
                    </span>
                </div>

                <p class="mt-1 text-xs text-zinc-500">
                    Preview of the optimized source code.
                </p>
            </div>

            <button
                type="button"
                @click="copyOutput"
                :disabled="!output"
                class="inline-flex items-center gap-2 rounded-xs border border-zinc-200 bg-white px-3 py-2 text-xs font-medium text-zinc-600 transition hover:bg-zinc-50 hover:text-zinc-900 disabled:cursor-not-allowed disabled:opacity-50"
            >
                <Check
                    v-if="copied"
                    :size="14"
                    class="text-emerald-600"
                />

                <Copy v-else :size="14" />

                {{ copied ? "Copied" : "Copy output" }}
            </button>
        </div>

        <!-- Code Editor -->
        <div class="h-[520px] max-h-[65vh] min-h-[320px] bg-white">
            <IDE_Content
                :model-value="output"
                :language="format || 'javascript'"
                :readonly="true"
                :line-wrapping="true"
                :font-size="12"
                :tab-size="2"
                placeholder="Optimized output will appear here..."
            />
        </div>

        <!-- Footer -->
        <div
            class="flex items-center justify-between border-t border-zinc-200 px-5 py-3"
        >
            <span class="text-[11px] text-zinc-400">
                {{ characterCount }} characters
            </span>

            <span
                class="inline-flex items-center gap-1.5 text-[11px] text-zinc-500"
            >
                <CheckCircle2
                    :size="12"
                    class="text-emerald-600"
                />
                Optimization completed
            </span>
        </div>
    </section>
</template>
