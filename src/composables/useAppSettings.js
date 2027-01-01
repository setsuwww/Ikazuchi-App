import { getCurrentInstance, onBeforeUnmount, onMounted, reactive, ref, watch } from "vue";
import {
  DEFAULT_SETTINGS,
  getSettings,
  resetSettings,
  updateSettings,
} from "../lib/tauri/store";

const settings = reactive(structuredClone(DEFAULT_SETTINGS));

let initialized = false;
let saveTimer;

function applyAppearance() {
  if (typeof document === "undefined") return;

  const root = document.documentElement;
  root.dataset.theme = settings.appearance.theme;
  root.dataset.accent = settings.appearance.accentColor;
  root.dataset.radius = settings.appearance.radius;
}

watch(
  () => [
    settings.appearance.theme,
    settings.appearance.accentColor,
    settings.appearance.radius,
  ],
  applyAppearance,
  { flush: "sync" },
);

async function initAppSettings() {
  if (initialized) return;

  const saved = await getSettings();

  Object.assign(settings.appearance, saved.appearance);
  Object.assign(settings.editor, saved.editor);
  Object.assign(settings.processing, saved.processing);
  Object.assign(settings.updates, saved.updates);

  applyAppearance();
  initialized = true;
}

async function saveAppSettings() {
  await updateSettings({
    appearance: { ...settings.appearance },
    editor: { ...settings.editor },
    processing: { ...settings.processing },
    updates: { ...settings.updates },
  });
}

async function restoreAppSettings() {
  const defaults = await resetSettings();

  Object.assign(settings.appearance, defaults.appearance);
  Object.assign(settings.editor, defaults.editor);
  Object.assign(settings.processing, defaults.processing);
  Object.assign(settings.updates, defaults.updates);

  applyAppearance();
}

export function useAppSettings(options = {}) {
  const { autoLoad = false } = options;

  const loading = ref(autoLoad);
  const saving = ref(false);
  const resetting = ref(false);
  const showResetModal = ref(false);
  const saveStatus = ref("");
  const errorMessage = ref("");

  function markSavedTemporarily() {
    saveStatus.value = "saved";
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveStatus.value = "";
    }, 2500);
  }

  async function loadSettingsForm() {
    loading.value = true;
    errorMessage.value = "";

    try {
      await initAppSettings();
    } catch (error) {
      errorMessage.value = "Failed to load local settings.";
      console.error(error);
    } finally {
      loading.value = false;
    }
  }

  async function handleSaveSettings() {
    saving.value = true;
    saveStatus.value = "";
    errorMessage.value = "";

    try {
      await saveAppSettings();
      markSavedTemporarily();
    } catch (error) {
      errorMessage.value = "Failed to save settings.";
      console.error(error);
    } finally {
      saving.value = false;
    }
  }

  function openResetModal() {
    showResetModal.value = true;
  }

  function closeResetModal() {
    if (resetting.value) return;
    showResetModal.value = false;
  }

  async function handleConfirmRestore() {
    resetting.value = true;
    errorMessage.value = "";

    try {
      await restoreAppSettings();
      showResetModal.value = false;
      markSavedTemporarily();
    } catch (error) {
      errorMessage.value = "Failed to restore default settings.";
      console.error(error);
    } finally {
      resetting.value = false;
    }
  }

  if (getCurrentInstance()) {
    if (autoLoad) {
      onMounted(() => {
        void loadSettingsForm();
      });
    }

    onBeforeUnmount(() => {
      clearTimeout(saveTimer);
    });
  }

  return {
    settings,
    loading,
    saving,
    resetting,
    showResetModal,
    saveStatus,
    errorMessage,
    initAppSettings,
    saveAppSettings,
    restoreAppSettings,
    applyAppearance,
    loadSettingsForm,
    handleSaveSettings,
    openResetModal,
    closeResetModal,
    handleConfirmRestore,
  };
}
