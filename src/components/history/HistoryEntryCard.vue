<script setup>
import { ArrowRight, Clock, LoaderCircle, WandSparkles, X, Zap } from "lucide-vue-next";
import BaseBadge from "../ui/BaseBadge.vue";
import { formatFileSize } from "../../lib/utils/format";
import { formatTimeDisplay } from "../../composables/useHistory";

defineProps({
  item: {
    type: Object,
    required: true,
  },
  deleting: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits(["delete"]);
</script>

<template>
  <article class="space-y-3 px-5 py-4 transition-colors hover:bg-zinc-50/50">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div class="flex flex-wrap items-center gap-2.5">
        <div
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg"
          :class="
            item.operation === 'simplify'
              ? 'bg-amber-50 text-amber-600'
              : 'bg-violet-50 text-violet-600'
          "
        >
          <WandSparkles v-if="item.operation === 'simplify'" :size="15" />
          <Zap v-else :size="15" />
        </div>

        <BaseBadge
          :variant="item.operation === 'simplify' ? 'warning' : 'accent'"
          bordered
          uppercase
        >
          {{ item.operation }}
        </BaseBadge>

        <BaseBadge uppercase>
          {{ item.before?.extensi || "FILE" }}
        </BaseBadge>

        <BaseBadge
          :variant="item.savedBytes >= 0 ? 'success' : 'danger'"
          mono
        >
          {{ item.savedBytes >= 0 ? "-" : "+"
          }}{{ Math.abs(item.savedPercentage || 0).toFixed(2) }}%
          ({{ formatFileSize(Math.abs(item.savedBytes || 0)) }})
        </BaseBadge>
      </div>

      <div class="flex items-center gap-3">
        <div
          class="inline-flex items-center gap-1.5 font-mono text-[11px] tabular-nums text-zinc-400"
        >
          <Clock :size="12" />
          <span>{{ formatTimeDisplay(item.waktu) }}</span>
        </div>

        <button
          type="button"
          :disabled="deleting"
          class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full text-zinc-400 transition hover:bg-red-500 hover:text-red-50 disabled:opacity-40"
          aria-label="Delete history entry"
          title="Delete entry"
          @click="emit('delete', item.id)"
        >
          <LoaderCircle v-if="deleting" :size="13" class="animate-spin" />
          <X v-else :size="14" />
        </button>
      </div>
    </div>

    <div
      class="grid grid-cols-1 items-center gap-3 lg:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]"
    >
      <div
        class="min-w-0 rounded-lg border border-zinc-200/80 bg-zinc-50/70 px-3.5 py-2.5"
      >
        <div class="flex items-center justify-between gap-2">
          <span
            class="text-[10px] font-semibold uppercase tracking-wider text-zinc-400"
          >
            Before
          </span>
          <span
            class="font-mono text-xs font-semibold tabular-nums text-zinc-700"
          >
            {{ formatFileSize(item.before?.ukuranFile || 0) }}
          </span>
        </div>

        <p class="mt-1 truncate text-xs font-medium text-zinc-800">
          {{ item.before?.namaFile }}
        </p>

        <p
          class="mt-0.5 truncate font-mono text-[11px] text-zinc-400"
          :title="item.before?.lokasiFile"
        >
          {{ item.before?.lokasiFile }}
        </p>
      </div>

      <div
        class="hidden items-center justify-center text-zinc-300 lg:flex"
        aria-hidden="true"
      >
        <ArrowRight :size="16" />
      </div>

      <div
        class="min-w-0 rounded-lg border border-zinc-200/80 bg-white px-3.5 py-2.5"
      >
        <div class="flex items-center justify-between gap-2">
          <span
            class="text-[10px] font-semibold uppercase tracking-wider text-violet-600"
          >
            After
          </span>
          <span
            class="font-mono text-xs font-semibold tabular-nums text-emerald-700"
          >
            {{ formatFileSize(item.after?.ukuran || 0) }}
          </span>
        </div>

        <p class="mt-1 truncate text-xs font-medium text-zinc-800">
          {{ item.after?.nama }}
        </p>

        <p
          class="mt-0.5 truncate font-mono text-[11px] text-zinc-400"
          :title="item.after?.lokasi"
        >
          {{ item.after?.lokasi }}
        </p>
      </div>
    </div>
  </article>
</template>
