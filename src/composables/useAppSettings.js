
import { reactive, watch } from "vue";
import {
  getSettings,
  updateSettings,
  resetSettings,
} from "../lib/tauri/store.js";

const settings = reactive({
  appearance: {
    theme: "light",
    accentColor: "violet",
    radius: "soft",
  },
  editor: {
    fontSize: 14,
    tabSize: 2,
    wordWrap: true,
    minimap: false,
  },
  processing: {
    preserveOriginal: true,
    createBackup: true,
    maxFileSize: 50,
  },
});

let initialized = false;

function applyAppearance() {
  if (typeof document === "undefined") return;

  const root = document.documentElement;

  root.dataset.theme = settings.appearance.theme;
  root.dataset.accent = settings.appearance.accentColor;
  root.dataset.radius = settings.appearance.radius;
}

// Appearance langsung berubah saat pilihan diklik.
watch(
  () => [
    settings.appearance.theme,
    settings.appearance.accentColor,
    settings.appearance.radius,
  ],
  applyAppearance,
  { flush: "sync" }
);

async function initAppSettings() {
  if (initialized) return;

  const saved = await getSettings();

  Object.assign(settings.appearance, saved.appearance);
  Object.assign(settings.editor, saved.editor);
  Object.assign(settings.processing, saved.processing);

  applyAppearance();
  initialized = true;
}

async function saveAppSettings() {
  await updateSettings({
    appearance: { ...settings.appearance },
    editor: { ...settings.editor },
    processing: { ...settings.processing },
  });
}

async function restoreAppSettings() {
  const defaults = await resetSettings();

  Object.assign(settings.appearance, defaults.appearance);
  Object.assign(settings.editor, defaults.editor);
  Object.assign(settings.processing, defaults.processing);

  applyAppearance();
}

export function useAppSettings() {
  return {
    settings, // Bukan readonly(settings)!
    initAppSettings,
    saveAppSettings,
    restoreAppSettings,
    applyAppearance,
  };
}
