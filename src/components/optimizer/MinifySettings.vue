<script setup>
defineProps({
    maxSizeMb: {
        type: Number,
        default: 50,
    },
    disabled: {
        type: Boolean,
        default: false,
    },
});

const emit = defineEmits(["update:maxSizeMb"]);
</script>

<template>
    <section class="rounded-xl border border-neutral-200 bg-white p-5">
        <div>
            <h2 class="text-sm font-semibold text-neutral-900">
                Optimization Settings
            </h2>
            <p class="mt-1 text-xs text-neutral-500">
                Configure the maximum size allowed for each source file.
            </p>
        </div>

        <div class="mt-5 max-w-xs">
            <label
                for="max-size"
                class="mb-2 block text-xs font-medium text-neutral-600"
            >
                Maximum file size
            </label>

            <div class="relative">
                <input
                    id="max-size"
                    type="number"
                    min="1"
                    max="500"
                    :value="maxSizeMb"
                    :disabled="disabled"
                    @input="emit('update:maxSizeMb', Math.max(1, Number($event.target.value) || 1))"
                    class="w-full rounded-lg border border-neutral-200 bg-white px-3 py-2.5 pr-12 text-sm text-neutral-800 outline-none transition focus:border-violet-400 disabled:bg-neutral-50"
                />

                <span class="absolute right-3 top-1/2 -translate-y-1/2 text-xs text-neutral-400">
                    MB
                </span>
            </div>

            <p class="mt-2 text-[11px] text-neutral-400">
                Files exceeding this limit will be rejected.
            </p>
        </div>
    </section>
</template>
