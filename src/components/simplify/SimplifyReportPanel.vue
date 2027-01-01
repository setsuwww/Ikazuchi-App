<script setup>
import { computed, ref } from "vue";
import {
  AlertTriangle,
  CheckCircle2,
  FileDiff,
  Info,
  ShieldCheck,
  Sparkles,
} from "lucide-vue-next";
import BaseCard from "../ui/BaseCard.vue";
import BaseBadge from "../ui/BaseBadge.vue";

const props = defineProps({
  fileName: {
    type: String,
    default: "",
  },
  findings: {
    type: Array,
    default: () => [],
  },
  diff: {
    type: Array,
    default: () => [],
  },
  validation: {
    type: Object,
    default: null,
  },
  unchanged: {
    type: Boolean,
    default: false,
  },
});

const activeTab = ref("findings");

const changedLineCount = computed(() =>
  props.diff.filter((line) => line.kind === "added" || line.kind === "removed")
    .length,
);

const appliedCount = computed(
  () => props.findings.filter((item) => item.applied).length,
);

const reviewCount = computed(
  () => props.findings.filter((item) => item.safety === "review").length,
);

const tabs = computed(() => [
  {
    id: "findings",
    label: "Findings",
    icon: Sparkles,
    count: props.findings.length,
  },
  {
    id: "diff",
    label: "Diff",
    icon: FileDiff,
    count: changedLineCount.value,
  },
  {
    id: "validation",
    label: "Validation",
    icon: ShieldCheck,
    count: props.validation?.checks?.length ?? 0,
  },
]);

function formatLocation(location) {
  if (!location) return "";
  return `L${location.line}:C${location.column}`;
}

function getValidationBadgeVariant(status) {
  if (status === "passed") return "success";
  if (status === "failed") return "danger";
  if (status === "unverified") return "warning";
  return "neutral";
}

function getValidationStatusLabel(status) {
  switch (status) {
    case "passed":
      return "Passed";
    case "failed":
      return "Failed";
    case "unverified":
      return "Unverified";
    default:
      return "Not run";
  }
}

function getFindingBadge(finding) {
  if (finding.applied && finding.safety === "safe") {
    return { variant: "success", label: "Safe · Applied" };
  }
  if (finding.applied && finding.safety === "review") {
    return { variant: "warning", label: "Review · Applied" };
  }
  return { variant: "warning", label: "Needs review" };
}
</script>

<template>
  <BaseCard
    title="Analysis Report"
    :subtitle="`Inspect findings, line diff, and validation status for ${fileName || 'active source'}.`"
    overflow-hidden
  >
    <template #header-right>
      <div class="flex flex-wrap items-center gap-2">
        <BaseBadge v-if="unchanged" variant="neutral" bordered>
          No edits needed
        </BaseBadge>
        <BaseBadge v-if="appliedCount > 0" variant="success" bordered mono>
          {{ appliedCount }} applied
        </BaseBadge>
        <BaseBadge v-if="reviewCount > 0" variant="warning" bordered mono>
          {{ reviewCount }} review
        </BaseBadge>
      </div>
    </template>

    <!-- Tab Bar -->
    <div
      role="tablist"
      aria-label="Analysis report sections"
      class="flex flex-wrap items-center gap-1 border-b border-zinc-100 bg-zinc-50 px-5 py-2.5"
    >
      <button
        v-for="tab in tabs"
        :key="tab.id"
        type="button"
        role="tab"
        :aria-selected="activeTab === tab.id"
        class="inline-flex h-8 items-center gap-2 rounded-md px-3 text-xs font-medium transition-colors"
        :class="
          activeTab === tab.id
            ? 'border border-zinc-200 bg-white text-zinc-900 shadow-xs'
            : 'border border-transparent text-zinc-500 hover:bg-zinc-100 hover:text-zinc-800'
        "
        @click="activeTab = tab.id"
      >
        <component :is="tab.icon" :size="14" />
        <span>{{ tab.label }}</span>
        <span
          class="rounded-full px-1.5 py-0.5 font-mono text-[10px] tabular-nums"
          :class="
            activeTab === tab.id
              ? 'bg-violet-50 text-violet-700'
              : 'bg-zinc-200/70 text-zinc-600'
          "
        >
          {{ tab.count }}
        </span>
      </button>
    </div>

    <!-- Findings Tab -->
    <div v-if="activeTab === 'findings'" class="p-5">
      <div
        v-if="!findings.length"
        class="flex flex-col items-center justify-center rounded-md border border-dashed border-zinc-200 bg-zinc-50 px-6 py-10 text-center"
      >
        <CheckCircle2 :size="20" class="text-emerald-600" />
        <p class="mt-2.5 text-sm font-medium text-zinc-800">
          Code is already clean
        </p>
        <p class="mt-1 max-w-md text-xs leading-5 text-zinc-500">
          No safe simplifications or review findings were detected. Original
          source code was preserved verbatim.
        </p>
      </div>

      <ul v-else class="space-y-3">
        <li
          v-for="finding in findings"
          :key="finding.id"
          class="rounded-md border border-zinc-200 bg-white p-4"
        >
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div class="min-w-0">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="text-xs font-semibold text-zinc-900">
                  {{ finding.title }}
                </h3>
                <span
                  v-if="finding.location"
                  class="font-mono text-[11px] text-zinc-500"
                >
                  {{ formatLocation(finding.location) }}
                </span>
              </div>
              <p class="mt-1 text-xs leading-5 text-zinc-600">
                {{ finding.description }}
              </p>
            </div>

            <BaseBadge :variant="getFindingBadge(finding).variant" bordered>
              {{ getFindingBadge(finding).label }}
            </BaseBadge>
          </div>

          <dl class="mt-3 grid grid-cols-1 gap-2 border-t border-zinc-100 pt-3 text-xs md:grid-cols-2">
            <div>
              <dt class="font-medium text-zinc-500">Why it matters</dt>
              <dd class="mt-0.5 leading-5 text-zinc-700">
                {{ finding.whyItMatters }}
              </dd>
            </div>
            <div>
              <dt class="font-medium text-zinc-500">Suggested improvement</dt>
              <dd class="mt-0.5 leading-5 text-zinc-700">
                {{ finding.suggestedImprovement }}
              </dd>
            </div>
          </dl>
        </li>
      </ul>
    </div>

    <!-- Diff Tab -->
    <div v-else-if="activeTab === 'diff'" class="p-5">
      <div
        v-if="!diff.length"
        class="flex flex-col items-center justify-center rounded-md border border-dashed border-zinc-200 bg-zinc-50 px-6 py-10 text-center"
      >
        <Info :size="20" class="text-zinc-400" />
        <p class="mt-2.5 text-sm font-medium text-zinc-800">
          No differences to display
        </p>
        <p class="mt-1 max-w-md text-xs leading-5 text-zinc-500">
          The output matches the original source line for line.
        </p>
      </div>

      <div
        v-else
        class="max-h-96 overflow-auto rounded-md border border-zinc-200 bg-white font-mono text-xs"
      >
        <table class="w-full border-collapse">
          <tbody>
            <tr
              v-for="(line, index) in diff"
              :key="index"
              :class="{
                'bg-rose-50 text-rose-800': line.kind === 'removed',
                'bg-emerald-50 text-emerald-800': line.kind === 'added',
                'text-zinc-700': line.kind === 'context',
              }"
            >
              <td
                class="w-12 select-none border-r border-zinc-100 px-2 py-0.5 text-right text-[11px] tabular-nums text-zinc-400"
              >
                {{ line.originalLine ?? "" }}
              </td>
              <td
                class="w-12 select-none border-r border-zinc-100 px-2 py-0.5 text-right text-[11px] tabular-nums text-zinc-400"
              >
                {{ line.modifiedLine ?? "" }}
              </td>
              <td class="w-6 select-none px-2 py-0.5 text-center font-semibold">
                {{
                  line.kind === "added"
                    ? "+"
                    : line.kind === "removed"
                      ? "-"
                      : " "
                }}
              </td>
              <td class="whitespace-pre px-2 py-0.5">{{ line.content }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <!-- Validation Tab -->
    <div v-else class="space-y-4 p-5">
      <div
        v-if="!validation?.checks?.length"
        class="rounded-md border border-dashed border-zinc-200 bg-zinc-50 px-6 py-8 text-center text-xs text-zinc-500"
      >
        Validation details are not available yet. Run Analyze &amp; Simplify to
        populate checks.
      </div>

      <template v-else>
        <ul class="divide-y divide-zinc-100 rounded-md border border-zinc-200">
          <li
            v-for="check in validation.checks"
            :key="`${check.category}-${check.name}`"
            class="flex flex-wrap items-start justify-between gap-3 px-4 py-3"
          >
            <div class="min-w-0">
              <div class="flex flex-wrap items-center gap-2">
                <span class="text-xs font-semibold text-zinc-900">
                  {{ check.name }}
                </span>
                <span class="text-[10px] uppercase tracking-wide text-zinc-400">
                  {{ check.category }}
                </span>
              </div>
              <p class="mt-1 text-xs leading-5 text-zinc-600">
                {{ check.detail }}
              </p>
            </div>

            <BaseBadge
              :variant="getValidationBadgeVariant(check.status)"
              bordered
            >
              {{ getValidationStatusLabel(check.status) }}
            </BaseBadge>
          </li>
        </ul>

        <div
          v-if="validation.unverifiedAssumptions?.length"
          class="rounded-md border border-amber-200 bg-amber-50 p-4"
        >
          <div class="flex items-center gap-2 text-xs font-semibold text-amber-800">
            <AlertTriangle :size="14" />
            <span>Unverified assumptions</span>
          </div>
          <ul class="mt-2 list-disc space-y-1 pl-5 text-xs leading-5 text-amber-800">
            <li
              v-for="(assumption, idx) in validation.unverifiedAssumptions"
              :key="idx"
            >
              {{ assumption }}
            </li>
          </ul>
        </div>
      </template>
    </div>
  </BaseCard>
</template>
