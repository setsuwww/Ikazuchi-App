import { computed, ref, watch } from "vue";
import { isTauri } from "@tauri-apps/api/core";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { getAppInfo } from "../lib/tauri/commands";
import { formatFileError } from "../lib/utils/format";
import { useAppSettings } from "./useAppSettings";

const INITIAL_CHECK_DELAY_MS = 5000;
const CHECK_INTERVAL_MS = 12 * 60 * 60 * 1000;

const status = ref("idle");
const currentVersion = ref("0.1.0");
const updateInfo = ref(null);
const modalOpen = ref(false);
const downloadProgress = ref(0);
const downloadedBytes = ref(0);
const totalBytes = ref(0);
const errorMessage = ref("");
const lastCheckedAt = ref("");

let pendingUpdate = null;
let versionLoaded = false;
let initialTimer = null;
let intervalTimer = null;
let watcherStop = null;
let autoChecksStarted = false;

function formatUpdaterError(error, phase = "check") {
  const raw = formatFileError(error);
  const lower = raw.toLowerCase();

  if (lower.includes("signature") || lower.includes("pubkey") || lower.includes("minisign")) {
    return "Update signature verification failed. The download was rejected and will not be installed.";
  }

  if (lower.includes("network") || lower.includes("fetch") || lower.includes("timeout") || lower.includes("connect")) {
    return phase === "install"
      ? "Download interrupted due to a network error. Please try again."
      : "Unable to reach the update server. Check your internet connection and try again.";
  }

  if (phase === "install") {
    return `Failed to download or install the update: ${raw}`;
  }

  return `Failed to check for updates: ${raw}`;
}

async function closePendingUpdate() {
  if (!pendingUpdate) return;
  const handle = pendingUpdate;
  pendingUpdate = null;

  try {
    if (typeof handle.close === "function") {
      await handle.close();
    }
  } catch {
    // Best-effort cleanup of native updater resource.
  }
}

async function ensureAppVersion() {
  if (versionLoaded) return currentVersion.value;

  try {
    const info = await getAppInfo();
    if (info?.version) {
      currentVersion.value = info.version;
    }
    versionLoaded = true;
  } catch {
    // Keep fallback version when app info cannot be loaded.
  }

  return currentVersion.value;
}

function clearTimers() {
  if (initialTimer !== null) {
    clearTimeout(initialTimer);
    initialTimer = null;
  }
  if (intervalTimer !== null) {
    clearInterval(intervalTimer);
    intervalTimer = null;
  }
}

export function useAppUpdater() {
  const { settings, saveAppSettings } = useAppSettings();

  const isDesktopRuntime = computed(() => isTauri());
  const isDevBuild = computed(() => Boolean(import.meta.env.DEV));
  const isUpdaterSupported = computed(
    () => isDesktopRuntime.value && !isDevBuild.value,
  );
  const isBusy = computed(
    () =>
      status.value === "checking" ||
      status.value === "downloading" ||
      status.value === "installing",
  );

  async function checkForUpdates({ manual = false } = {}) {
    if (isBusy.value) return null;

    await ensureAppVersion();

    if (!isDesktopRuntime.value) {
      if (manual) {
        status.value = "error";
        errorMessage.value =
          "Automatic updates are only available in the Ikazuchi desktop application.";
      }
      return null;
    }

    if (isDevBuild.value) {
      if (manual) {
        status.value = "error";
        errorMessage.value =
          "Update checks are disabled in development builds.";
      }
      return null;
    }

    status.value = "checking";
    errorMessage.value = "";

    try {
      const update = await check();
      lastCheckedAt.value = new Date().toISOString();

      if (!update) {
        await closePendingUpdate();
        updateInfo.value = null;
        status.value = "up-to-date";
        return null;
      }

      if (!manual && settings.updates.skippedVersion === update.version) {
        if (typeof update.close === "function") {
          try {
            await update.close();
          } catch {
            // Ignore cleanup errors.
          }
        }
        status.value = "idle";
        return null;
      }

      await closePendingUpdate();
      pendingUpdate = update;
      updateInfo.value = {
        version: update.version,
        currentVersion: update.currentVersion || currentVersion.value,
        body: typeof update.body === "string" ? update.body : "",
        date: typeof update.date === "string" ? update.date : "",
      };
      downloadProgress.value = 0;
      downloadedBytes.value = 0;
      totalBytes.value = 0;
      status.value = "available";
      modalOpen.value = true;
      return updateInfo.value;
    } catch (error) {
      lastCheckedAt.value = new Date().toISOString();
      if (manual) {
        status.value = "error";
        errorMessage.value = formatUpdaterError(error, "check");
      } else {
        status.value = "idle";
        console.warn("Background update check failed:", error);
      }
      return null;
    }
  }

  function openUpdateModal() {
    if (!updateInfo.value) return;
    errorMessage.value = "";
    modalOpen.value = true;
  }

  function dismissModal() {
    if (status.value === "downloading" || status.value === "installing") {
      return;
    }
    modalOpen.value = false;
  }

  async function postponeUpdate() {
    if (status.value === "downloading" || status.value === "installing") {
      return;
    }

    const skipped = updateInfo.value?.version;
    modalOpen.value = false;

    if (skipped && settings.updates.skippedVersion !== skipped) {
      settings.updates.skippedVersion = skipped;
      try {
        await saveAppSettings();
      } catch (error) {
        console.warn("Failed to persist postponed update version:", error);
      }
    }
  }

  async function installUpdate() {
    if (!pendingUpdate || status.value === "downloading" || status.value === "installing") {
      return;
    }

    status.value = "downloading";
    errorMessage.value = "";
    downloadProgress.value = 0;
    downloadedBytes.value = 0;
    totalBytes.value = 0;

    try {
      await pendingUpdate.downloadAndInstall((event) => {
        if (event.event === "Started") {
          const length = Number(event.data?.contentLength ?? 0);
          totalBytes.value = length > 0 ? length : 0;
          downloadedBytes.value = 0;
          downloadProgress.value = length > 0 ? 0 : null;
        } else if (event.event === "Progress") {
          const chunk = Number(event.data?.chunkLength ?? 0);
          downloadedBytes.value += chunk;
          if (totalBytes.value > 0) {
            downloadProgress.value = Math.min(
              100,
              Math.round((downloadedBytes.value / totalBytes.value) * 100),
            );
          }
        } else if (event.event === "Finished") {
          status.value = "installing";
          downloadProgress.value = 100;
        }
      });

      if (
        updateInfo.value?.version &&
        settings.updates.skippedVersion === updateInfo.value.version
      ) {
        settings.updates.skippedVersion = "";
        try {
          await saveAppSettings();
        } catch {
          // Non-fatal before relaunch.
        }
      }

      status.value = "ready";
      await relaunch();
    } catch (error) {
      status.value = "error";
      errorMessage.value = formatUpdaterError(error, "install");
    }
  }

  function scheduleAutoChecks() {
    clearTimers();

    if (!isUpdaterSupported.value || !settings.updates.autoCheck) {
      return;
    }

    initialTimer = setTimeout(() => {
      void checkForUpdates({ manual: false });
    }, INITIAL_CHECK_DELAY_MS);

    intervalTimer = setInterval(() => {
      void checkForUpdates({ manual: false });
    }, CHECK_INTERVAL_MS);
  }

  async function startAutoUpdateChecks() {
    await ensureAppVersion();

    if (autoChecksStarted) return;
    autoChecksStarted = true;

    scheduleAutoChecks();

    watcherStop = watch(
      () => settings.updates.autoCheck,
      () => {
        scheduleAutoChecks();
      },
    );
  }

  function stopAutoUpdateChecks() {
    clearTimers();
    if (watcherStop) {
      watcherStop();
      watcherStop = null;
    }
    autoChecksStarted = false;
  }

  return {
    status,
    currentVersion,
    updateInfo,
    modalOpen,
    downloadProgress,
    downloadedBytes,
    totalBytes,
    errorMessage,
    lastCheckedAt,
    isDesktopRuntime,
    isDevBuild,
    isUpdaterSupported,
    isBusy,
    ensureAppVersion,
    checkForUpdates,
    openUpdateModal,
    dismissModal,
    postponeUpdate,
    installUpdate,
    startAutoUpdateChecks,
    stopAutoUpdateChecks,
  };
}
