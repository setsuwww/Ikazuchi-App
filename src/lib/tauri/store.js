import { isTauri } from "@tauri-apps/api/core";
import { load } from "@tauri-apps/plugin-store";

const BROWSER_SETTINGS_KEY = "ikazuchi.settings";

export const DEFAULT_SETTINGS = {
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
  updates: {
    autoCheck: true,
    skippedVersion: "",
  },
};

let storeInstance = null;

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
    if (isTauri()) {
      const tauriStore = await load("settings.json", { autoSave: 100 });
      storeInstance = {
        get: (key) => tauriStore.get(key),
        set: (key, value) => tauriStore.set(key, value),
        save: () => tauriStore.save(),
      };
    } else {
      storeInstance = createBrowserStore();
    }
  }

  return storeInstance;
}

function mergeSettings(base, patch = {}) {
  return {
    appearance: {
      ...base.appearance,
      ...patch.appearance,
    },
    editor: {
      ...base.editor,
      ...patch.editor,
    },
    processing: {
      ...base.processing,
      ...patch.processing,
    },
    updates: {
      ...base.updates,
      ...patch.updates,
    },
  };
}

export async function getSettings() {
  const store = await getStore();
  const settings = await store.get("settings");

  if (!settings) {
    await store.set("settings", DEFAULT_SETTINGS);
    await store.save();
    return structuredClone(DEFAULT_SETTINGS);
  }

  return mergeSettings(DEFAULT_SETTINGS, settings);
}

export async function updateSettings(updates) {
  const store = await getStore();
  const current = await getSettings();
  const updated = mergeSettings(current, updates);

  await store.set("settings", updated);
  await store.save();

  return updated;
}

export async function resetSettings() {
  const store = await getStore();
  const defaults = structuredClone(DEFAULT_SETTINGS);

  await store.set("settings", defaults);
  await store.save();

  return defaults;
}
