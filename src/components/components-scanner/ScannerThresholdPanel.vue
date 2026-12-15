<script setup>
import {
    SlidersHorizontal,
    AlertTriangle,
    CheckCircle2,
} from "lucide-vue-next";

defineProps({
    threshold: { type: Number, required: true },
    disabled: { type: Boolean, default: false },
});

const emit = defineEmits(["update:threshold"]);

const presets = [250, 500, 800, 1000];

function updateValue(raw) {
    const parsed = Number(raw);
    emit("update:threshold", Math.max(1, Math.min(100000, parsed || 500)));
}
</script>

<template>
    <section class="rounded-lg border border-zinc-200 bg-white p-5">
        <div class="flex items-center gap-2">
          <SlidersHorizontal :size="16" class="text-violet-600" />
          <h2 class="text-sm font-semibold text-zinc-900">
            Line threshold
          </h2>
        </div>

        <p class="mt-2 text-xs leading-5 text-zinc-500">
            Set the maximum lines before a file is flagged for
            splitting.
        </p>

        <div class="mt-4 space-y-3">
            <label class="block">
                <span class="text-[11px] font-medium text-zinc-500">
                    Warning limit
                </span>

                <div class="mt-1.5 flex items-center gap-2">
                    <input
                        type="number"
                        min="1"
                        max="100000"
                        :disabled="disabled"
                        :value="threshold"
                        class="h-9 w-full rounded-full border border-zinc-200 bg-zinc-50/70 px-3 font-mono text-xs font-semibold text-zinc-900 outline-none transition focus:border-violet-500 focus:bg-white disabled:opacity-50"
                        @change="updateValue($event.target.value)"
                    />
                    <span class="shrink-0 text-xs text-zinc-400">lines</span>
                </div>
            </label>

            <div>
                <p class="text-[11px] font-medium text-zinc-500">
                    Quick presets
                </p>
                <div class="mt-2 flex flex-wrap gap-1.5">
                    <button
                        v-for="preset in presets"
                        :key="preset"
                        type="button"
                        :disabled="disabled"
                        class="rounded-full px-2.5 py-1 font-mono text-[11px] font-medium transition disabled:opacity-50"
                        :class="
                            threshold === preset
                                ? 'border border-violet-200 bg-violet-50 text-violet-700'
                                : 'border border-zinc-200 bg-white text-zinc-600 hover:bg-zinc-50'
                        "
                        @click="updateValue(preset)"
                    >
                        {{ preset }}
                    </button>
                </div>
            </div>
        </div>

        <div class="mt-4 space-y-2 border-t border-zinc-100 pt-4 text-[11px]">
            <div class="flex items-center gap-2 text-emerald-700">
                <CheckCircle2 :size="13" class="shrink-0 text-emerald-600" />
                <span
                    >≤ {{ threshold.toLocaleString("en-US") }} lines · Within
                    limit</span
                >
            </div>

            <div class="flex items-center gap-2 text-amber-700">
                <AlertTriangle :size="13" class="shrink-0 text-amber-600" />
                <span
                    >&gt; {{ threshold.toLocaleString("en-US") }} lines ·
                    Component warning</span
                >
            </div>
        </div>
    </section>
</template>
