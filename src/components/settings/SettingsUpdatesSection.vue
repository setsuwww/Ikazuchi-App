<script setup>
import { computed, onMounted } from "vue";
import { Download, RefreshCw } from "lucide-vue-next";
import SettingsSectionCard from "./SettingsSectionCard.vue";
import BaseBadge from "../ui/BaseBadge.vue";
import BaseButton from "../ui/BaseButton.vue";
import { useAppUpdater } from "../../composables/useAppUpdater";

defineProps({
  updates: {
    type: Object,
    required: true,
  },
});

const {
  status,
  currentVersion,
  updateInfo,
  errorMessage,
  lastCheckedAt,
  isDesktopRuntime,
  isDevBuild,
  isBusy,
  ensureAppVersion,
  checkForUpdates,
  openUpdateModal,
} = useAppUpdater();

const statusBadge = computed(() => {
  if (!isDesktopRuntime.value) {
    return { variant: "neutral", label: "Browser preview" };
  }
  if (isDevBuild.value) {
    return { variant: "neutral", label: "Dev build" };
  }
  switch (status.value) {
    case "checking":
      return { variant: "info", label: "Checking..." };
    case "available":
      return {
        variant: "accent",
        label: `v${updateInfo.value?.version ?? ""} available`,
      };
    case "up-to-date":
      return { variant: "success", label: "Up to date" };
    case "downloading":
      return { variant: "info", label: "Downloading..." };
    case "installing":
      return { variant: "info", label: "Installing..." };
    case "error":
      return { variant: "danger", label: "Check failed" };
    default:
      return { variant: "neutral", label: "Idle" };
  }
});

const formattedLastChecked = computed(() => {
  if (!lastCheckedAt.value) return "Not checked yet in this session.";
  const parsed = new Date(lastCheckedAt.value);
  if (Number.isNaN(parsed.getTime())) return "Not checked yet in this session.";
  return `Last checked ${parsed.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}`;
});

onMounted(() => {
  void ensureAppVersion();
});
</script>

<template>
  <SettingsSectionCard
    id="updates"
    :icon="RefreshCw"
    title="Updates"
    description="Manage automatic desktop update checks and verify installed versions."
  >
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <div class="flex flex-wrap items-center gap-2">
          <p class="text-sm font-medium text-zinc-800">
            Ikazuchi Desktop
          </p>
          <BaseBadge variant="neutral" bordered mono>
            v{{ currentVersion }}
          </BaseBadge>
          <BaseBadge :variant="statusBadge.variant" bordered>
            {{ statusBadge.label }}
          </BaseBadge>
        </div>
        <p class="mt-1 text-xs text-zinc-500">
          {{ formattedLastChecked }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <BaseButton
          v-if="updateInfo"
          variant="primary"
          size="sm"
          :disabled="isBusy"
          @click="openUpdateModal"
        >
          <template #icon>
            <Download :size="14" />
          </template>
          View v{{ updateInfo.version }}
        </BaseButton>

        <BaseButton
          variant="outline"
          size="sm"
          :loading="status === 'checking'"
          :disabled="isBusy"
          @click="checkForUpdates({ manual: true })"
        >
          <template #icon>
            <RefreshCw :size="14" />
          </template>
          Check for Updates
        </BaseButton>
      </div>
    </div>

    <div
      v-if="status === 'error' && errorMessage"
      class="rounded-md border border-rose-200 bg-rose-50 px-4 py-2.5 text-xs leading-5 text-rose-700"
    >
      {{ errorMessage }}
    </div>

    <div class="h-px bg-zinc-100" />

    <label class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">
          Automatically check for updates
        </p>
        <p class="mt-1 text-xs text-zinc-500">
          Notify when a signed Ikazuchi Desktop release is available. Updates
          are never installed without your confirmation.
        </p>
      </div>

      <input
        v-model="updates.autoCheck"
        type="checkbox"
        class="h-4 w-4 accent-violet-600"
      />
    </label>
  </SettingsSectionCard>
</template>
