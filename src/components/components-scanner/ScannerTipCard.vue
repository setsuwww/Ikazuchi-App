<script setup>
import { Lightbulb } from "lucide-vue-next";
</script>

<template>
    <section class="rounded-lg border border-zinc-200 bg-white p-5">
        <div class="flex items-center gap-2">
          <Lightbulb :size="16" class="text-zinc-500" />
          <h2 class="text-sm font-semibold text-zinc-900">
            Refactoring tips
          </h2>
        </div>

        <ul
            class="mt-3 list-inside list-disc space-y-1.5 text-xs leading-5 text-zinc-500"
        >
            <li>Extract repeating UI cards or rows into child components.</li>
            <li>Move state and side-effects into dedicated composables.</li>
            <li>Separate pure helpers from template markup.</li>
        </ul>
    </section>
</template>
