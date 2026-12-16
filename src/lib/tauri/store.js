import { isTauri } from "@tauri-apps/api/core";
import { load } from "@tauri-apps/plugin-store";

let storeInstance = null;
const BROWSER_SETTINGS_KEY = "ikazuchi.settings";

const DEFAULT_SETTINGS = {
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
};

function createBrowserStore() {
  return {
    async get(key) {
      if (typeof localStorage === "undefined" || key !== "settings") {
        return null;
      }

      try {
        const raw = localStorage.getItem(BROWSER_SETTINGS_KEY);
        return raw ? JSON.parse(raw) : null;
      } catch {
        return null;
      }
    },
    async set(key, value) {
      if (typeof localStorage === "undefined" || key !== "settings") {
        return;
      }

      try {
        localStorage.setItem(BROWSER_SETTINGS_KEY, JSON.stringify(value));
      } catch {
        // Ignore storage quota errors in browser preview.
      }
    },
    async save() {},
  };
}

async function getStore() {
  if (!storeInstance) {
    storeInstance = isTauri()
      ? await load("settings.json", {
          autoSave: 100,
        })
      : createBrowserStore();
  }

  return storeInstance;
}

export async function getSettings() {
  const store = await getStore();
  const settings = await store.get("settings");

  if (!settings) {
    await store.set("settings", DEFAULT_SETTINGS);
    await store.save();

    return DEFAULT_SETTINGS;
  }

  return {
    ...DEFAULT_SETTINGS,
    ...settings,
    appearance: {
      ...DEFAULT_SETTINGS.appearance,
      ...settings.appearance,
    },
    editor: {
      ...DEFAULT_SETTINGS.editor,
      ...settings.editor,
    },
    processing: {
      ...DEFAULT_SETTINGS.processing,
      ...settings.processing,
    },
  };
}

export async function updateSettings(updates) {
  const store = await getStore();
  const current = await getSettings();

  const updated = {
    ...current,
    ...updates,
    appearance: {
      ...current.appearance,
      ...updates.appearance,
    },
    editor: {
      ...current.editor,
      ...updates.editor,
    },
    processing: {
      ...current.processing,
      ...updates.processing,
    },
  };

  await store.set("settings", updated);
  await store.save();

  return updated;
}

export async function resetSettings() {
  const store = await getStore();

  await store.set("settings", DEFAULT_SETTINGS);
  await store.save();

  return DEFAULT_SETTINGS;
}
