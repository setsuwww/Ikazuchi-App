<script setup>
import { FileText } from "lucide-vue-next";

defineProps({
    icon: {
        type: [Object, Function],
        default: FileText,
    },
    label: {
        type: String,
        required: true,
    },
    value: {
        type: String,
        required: true,
    },
    detail: {
        type: String,
        default: "",
    },
    accent: {
        type: Boolean,
        default: false,
    },
});
</script>

<template>
    <div class="rounded-lg border border-zinc-200 bg-white p-4">
        <div
            class="flex items-center gap-2"
            :class="accent ? 'text-sky-600' : 'text-zinc-500'"
        >
            <div class="p-2 rounded-full" :class="accent ? 'bg-sky-100/70' : 'bg-zinc-100'">
                <component :is="icon" :size="15" />
            </div>
            <p class="text-xs">{{ label }}</p>
        </div>

        <p
            class="mt-3 text-xl font-semibold font-mono"
            :class="accent ? 'text-sky-700' : 'text-zinc-700'"
        >
            {{ value }}
        </p>

        <p v-if="detail" class="mt-1 text-xs text-zinc-500">
            {{ detail }}
        </p>
    </div>
</template>
