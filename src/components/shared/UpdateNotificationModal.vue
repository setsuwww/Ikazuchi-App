<script setup>
import { computed } from "vue";
import { AlertTriangle, ArrowRight, CheckCircle2, Download, RefreshCw } from "lucide-vue-next";
import BaseModal from "../ui/BaseModal.vue";
import BaseBadge from "../ui/BaseBadge.vue";
import BaseButton from "../ui/BaseButton.vue";
import { formatFileSize } from "../../lib/utils/format";
import { useAppUpdater } from "../../composables/useAppUpdater";

const {
  status,
  currentVersion,
  updateInfo,
  modalOpen,
  downloadProgress,
  downloadedBytes,
  totalBytes,
  errorMessage,
  dismissModal,
  postponeUpdate,
  installUpdate,
} = useAppUpdater();

const isInstallingOrDownloading = computed(
  () => status.value === "downloading" || status.value === "installing",
);

const progressLabel = computed(() => {
  if (status.value === "installing") {
    return "Verifying signature and installing update...";
  }
  if (status.value === "ready") {
    return "Update installed. Restarting Ikazuchi...";
  }
  if (totalBytes.value > 0) {
    return `Downloading update... ${downloadProgress.value ?? 0}% (${formatFileSize(downloadedBytes.value)} / ${formatFileSize(totalBytes.value)})`;
  }
  return `Downloading update... ${formatFileSize(downloadedBytes.value)}`;
});

const releaseNotes = computed(() => {
  const body = updateInfo.value?.body?.trim();
  return body || "No release notes were provided for this version.";
});
</script>

<template>
  <BaseModal
    :open="modalOpen"
    max-width="lg"
    labelled-by="update-modal-title"
    :close-on-backdrop="!isInstallingOrDownloading"
    @close="dismissModal"
  >
    <div class="flex items-start gap-3">
      <div
        class="flex size-10 shrink-0 items-center justify-center rounded-lg"
        :class="
          status === 'error'
            ? 'bg-rose-50 text-rose-600'
            : status === 'ready'
              ? 'bg-emerald-50 text-emerald-600'
              : 'bg-violet-50 text-violet-600'
        "
      >
        <AlertTriangle v-if="status === 'error'" :size="19" />
        <CheckCircle2 v-else-if="status === 'ready'" :size="19" />
        <Download v-else :size="19" />
      </div>

      <div class="min-w-0 flex-1">
        <h2
          id="update-modal-title"
          class="text-base font-semibold text-zinc-900"
        >
          Update Available
        </h2>
        <p class="mt-1 text-xs leading-5 text-zinc-500">
          A new version of Ikazuchi is ready to download and install.
        </p>
      </div>
    </div>

    <!-- Version summary -->
    <div
      v-if="updateInfo"
      class="mt-5 flex flex-wrap items-center gap-2 rounded-md border border-zinc-200 bg-zinc-50 px-4 py-3 text-xs"
    >
      <span class="text-zinc-500">Version</span>
      <BaseBadge variant="neutral" bordered mono>
        v{{ updateInfo.currentVersion || currentVersion }}
      </BaseBadge>
      <ArrowRight :size="13" class="text-zinc-400" />
      <BaseBadge variant="accent" bordered mono>
        v{{ updateInfo.version }}
      </BaseBadge>
    </div>

    <!-- Release notes (plain-text interpolation only to prevent XSS) -->
    <div v-if="updateInfo" class="mt-4">
      <p class="text-[11px] font-semibold uppercase tracking-wide text-zinc-500">
        Release notes
      </p>
      <div
        class="mt-2 max-h-44 overflow-y-auto whitespace-pre-line rounded-md border border-zinc-200 bg-white px-4 py-3 text-xs leading-5 text-zinc-700"
      >
        {{ releaseNotes }}
      </div>
    </div>

    <!-- Download progress -->
    <div
      v-if="isInstallingOrDownloading || status === 'ready'"
      class="mt-4 space-y-2"
    >
      <p class="text-xs font-medium text-zinc-700">
        {{ progressLabel }}
      </p>
      <div class="h-2 w-full overflow-hidden rounded-full bg-zinc-100">
        <div
          class="h-full rounded-full bg-violet-600 transition-all duration-150"
          :class="downloadProgress === null ? 'w-1/2 animate-pulse' : ''"
          :style="
            downloadProgress !== null
              ? { width: `${downloadProgress}%` }
              : undefined
          "
        />
      </div>
    </div>

    <!-- Error feedback -->
    <div
      v-if="status === 'error' && errorMessage"
      class="mt-4 rounded-md border border-rose-200 bg-rose-50 px-4 py-3 text-xs leading-5 text-rose-700"
    >
      {{ errorMessage }}
    </div>

    <!-- Actions -->
    <div class="mt-6 flex flex-wrap items-center justify-end gap-2">
      <BaseButton
        v-if="status === 'error'"
        variant="outline"
        @click="dismissModal"
      >
        Close
      </BaseButton>
      <BaseButton
        v-else
        variant="outline"
        :disabled="isInstallingOrDownloading || status === 'ready'"
        @click="postponeUpdate"
      >
        Later
      </BaseButton>

      <BaseButton
        variant="primary"
        :loading="isInstallingOrDownloading"
        :disabled="status === 'ready'"
        @click="installUpdate"
      >
        <template #icon>
          <RefreshCw v-if="status === 'error'" :size="14" />
          <Download v-else :size="14" />
        </template>
        {{
          status === "installing"
            ? "Installing..."
            : status === "downloading"
              ? "Downloading..."
              : status === "error"
                ? "Retry Update"
                : status === "ready"
                  ? "Restarting..."
                  : "Update Now"
        }}
      </BaseButton>
    </div>
  </BaseModal>
</template>
