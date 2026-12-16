<script setup>
import { FileCode2 } from "lucide-vue-next";
import BaseEmptyState from "../ui/BaseEmptyState.vue";
</script>

<template>
  <section class="space-y-4">
    <div class="flex items-center justify-between">
      <h3 class="text-sm font-semibold text-zinc-900">Recent activity</h3>
      <span class="text-xs text-zinc-400">Your latest operations</span>
    </div>

    <BaseEmptyState
      :icon="FileCode2"
      title="Nothing here yet"
      description="Your optimization history will appear here."
      dashed
    />
  </section>
</template>
