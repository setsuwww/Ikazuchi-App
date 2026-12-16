<script setup>
import BaseCard from "../ui/BaseCard.vue";
import BaseBadge from "../ui/BaseBadge.vue";
import { getFileName } from "../../lib/utils/format";

defineProps({
  completed: {
    type: Number,
    default: 0,
  },
  total: {
    type: Number,
    default: 0,
  },
  percentage: {
    type: Number,
    default: 0,
  },
  succeeded: {
    type: Number,
    default: 0,
  },
  cancelled: {
    type: Number,
    default: 0,
  },
  failed: {
    type: Number,
    default: 0,
  },
  sourcePath: {
    type: String,
    default: "",
  },
});
</script>

<template>
  <BaseCard padded shadow>
    <div class="flex items-center justify-between gap-3">
      <div>
        <h2 v-once class="text-sm font-semibold text-zinc-900">
          Processing progress
        </h2>
        <p class="mt-0.5 text-xs text-zinc-500">
          {{ completed }} of {{ total }} files completed
        </p>
      </div>

      <BaseBadge variant="accent" bordered mono>
        {{ percentage }}%
      </BaseBadge>
    </div>

    <div class="mt-4 grid grid-cols-1 gap-3 sm:grid-cols-3">
      <div class="flex items-center gap-3 rounded-lg bg-emerald-50/70 py-2 pl-4">
        <div class="min-w-0">
          <p class="text-lg leading-tight font-semibold tabular-nums text-emerald-700">
            {{ succeeded }}
          </p>
          <p v-once class="text-[11px] font-medium text-emerald-600/90">
            Succeeded
          </p>
        </div>
      </div>

      <div class="flex items-center gap-3 rounded-lg bg-amber-50/70 py-2 pl-4">
        <div class="min-w-0">
          <p class="text-lg leading-tight font-semibold tabular-nums text-amber-700">
            {{ cancelled }}
          </p>
          <p v-once class="text-[11px] font-medium text-amber-600/90">
            Cancelled
          </p>
        </div>
      </div>

      <div class="flex items-center gap-3 rounded-lg bg-rose-50/70 py-2 pl-4">
        <div class="min-w-0">
          <p class="text-lg leading-tight font-semibold tabular-nums text-rose-700">
            {{ failed }}
          </p>
          <p v-once class="text-[11px] font-medium text-rose-600/90">Failed</p>
        </div>
      </div>
    </div>

    <div
      v-if="sourcePath"
      class="mt-4 flex items-center gap-2 border-t border-zinc-100 pt-3 text-xs text-zinc-500"
    >
      <span class="truncate">
        Processing:
        <span class="font-medium text-zinc-700">
          {{ getFileName(sourcePath) }}
        </span>
      </span>
    </div>
  </BaseCard>
</template>
