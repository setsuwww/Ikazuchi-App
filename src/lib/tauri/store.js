import { load } from "@tauri-apps/plugin-store";

let storeInstance = null;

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

async function getStore() {
  if (!storeInstance) {
    storeInstance = await load("settings.json", {
      autoSave: 100,
    });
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
