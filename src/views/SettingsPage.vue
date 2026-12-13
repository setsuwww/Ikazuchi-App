
<script setup>
import { ref, reactive, onMounted } from "vue";
import { getSettings, updateSettings, resetSettings } from "../lib/tauri/store.js";
import { Palette, Code2, Cpu, Save, RotateCcw, LoaderCircle, Check, AlertCircle } from "lucide-vue-next";

const loading = ref(true);
const saving = ref(false);
const resetting = ref(false);
const saveStatus = ref("");
const errorMessage = ref("");

const settings = reactive({
  appearance: {
    theme: "light",
    accentColor: "violet",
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

const sections = [
  {
    id: "appearance",
    label: "Appearance",
    description: "Customize how Ikazuchi looks.",
    icon: Palette,
  },
  {
    id: "editor",
    label: "Editor",
    description: "Configure your code editing preferences.",
    icon: Code2,
  },
  {
    id: "processing",
    label: "Processing",
    description: "Control how files are processed.",
    icon: Cpu,
  },
];

async function loadSettings() {
  loading.value = true;
  errorMessage.value = "";

  try {
    const saved = await getSettings();

    Object.assign(settings.appearance, saved.appearance);
    Object.assign(settings.editor, saved.editor);
    Object.assign(settings.processing, saved.processing);
  } catch (error) {
    errorMessage.value = "Failed to load local settings.";
    console.error("Failed to load settings:", error);
  } finally {
    loading.value = false;
  }
}

async function saveSettings() {
  saving.value = true;
  saveStatus.value = "";
  errorMessage.value = "";

  try {
    await updateSettings({
      appearance: { ...settings.appearance },
      editor: { ...settings.editor },
      processing: { ...settings.processing },
    });

    saveStatus.value = "saved";

    setTimeout(() => {
      saveStatus.value = "";
    }, 2500);
  } catch (error) {
    errorMessage.value = "Failed to save settings.";
    console.error("Failed to save settings:", error);
  } finally {
    saving.value = false;
  }
}

async function restoreDefaults() {
  const confirmed = window.confirm(
    "Restore all settings to their default values?"
  );

  if (!confirmed) return;

  resetting.value = true;
  errorMessage.value = "";

  try {
    const defaults = await resetSettings();

    Object.assign(settings.appearance, defaults.appearance);
    Object.assign(settings.editor, defaults.editor);
    Object.assign(settings.processing, defaults.processing);

    saveStatus.value = "saved";
  } catch (error) {
    errorMessage.value = "Failed to restore default settings.";
    console.error("Failed to reset settings:", error);
  } finally {
    resetting.value = false;
  }
}

onMounted(loadSettings);
</script>

<template>
  <div class="mx-auto p-8">
    <div class="mb-8">
      <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">
        Settings
      </h1>

      <p class="mt-1 text-sm text-zinc-500">
        Manage your local application preferences.
      </p>
    </div>

    <div
      v-if="loading"
      class="flex min-h-64 items-center justify-center gap-3 text-sm text-zinc-500"
    >
      <LoaderCircle :size="18" class="animate-spin" />
      Loading settings...
    </div>

    <template v-else>
      <div
        v-if="errorMessage"
        class="mb-6 flex items-center gap-2 border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-700"
      >
        <AlertCircle :size="16" />
        {{ errorMessage }}
      </div>

      <div class="space-y-8">
        <!-- Appearance -->
        <section
          id="appearance"
          class="border border-zinc-200 bg-white"
        >
          <div class="flex items-start gap-3 border-b border-zinc-200 px-6 py-5">
            <div class="mt-0.5 text-violet-600">
              <Palette :size="19" />
            </div>

            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Appearance
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                Customize how Ikazuchi looks.
              </p>
            </div>
          </div>

          <div class="space-y-5 px-6 py-5">
            <div class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">Theme</p>
                <p class="mt-1 text-xs text-zinc-500">
                  Choose your preferred interface theme.
                </p>
              </div>

              <select
                v-model="settings.appearance.theme"
                class="w-40 border border-zinc-200 bg-white px-3 py-2 text-sm text-zinc-700 outline-none focus:border-violet-500"
              >
                <option value="light">Light</option>
                <option value="dark">Dark</option>
                <option value="system">System</option>
              </select>
            </div>

            <div class="h-px bg-zinc-100"></div>

            <div class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">
                  Accent color
                </p>
                <p class="mt-1 text-xs text-zinc-500">
                  The primary accent used throughout the application.
                </p>
              </div>

              <div class="flex items-center gap-2 text-sm text-zinc-700">
                <span class="h-3 w-3 bg-violet-600"></span>
                Violet
              </div>
            </div>
          </div>
        </section>

        <!-- Editor -->
        <section
          id="editor"
          class="border border-zinc-200 bg-white"
        >
          <div class="flex items-start gap-3 border-b border-zinc-200 px-6 py-5">
            <div class="mt-0.5 text-violet-600">
              <Code2 :size="19" />
            </div>

            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Editor
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                Configure your code editing preferences.
              </p>
            </div>
          </div>

          <div class="space-y-5 px-6 py-5">
            <div class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">Font size</p>
                <p class="mt-1 text-xs text-zinc-500">
                  Default editor font size.
                </p>
              </div>

              <div class="flex items-center gap-2">
                <button
                  type="button"
                  class="h-8 w-8 border border-zinc-200 text-zinc-600 hover:bg-zinc-50"
                  @click="settings.editor.fontSize = Math.max(10, settings.editor.fontSize - 1)"
                >
                  −
                </button>

                <span class="w-8 text-center font-mono text-sm">
                  {{ settings.editor.fontSize }}
                </span>

                <button
                  type="button"
                  class="h-8 w-8 border border-zinc-200 text-zinc-600 hover:bg-zinc-50"
                  @click="settings.editor.fontSize = Math.min(24, settings.editor.fontSize + 1)"
                >
                  +
                </button>
              </div>
            </div>

            <div class="h-px bg-zinc-100"></div>

            <div class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">Tab size</p>
                <p class="mt-1 text-xs text-zinc-500">
                  Number of spaces per indentation.
                </p>
              </div>

              <select
                v-model.number="settings.editor.tabSize"
                class="w-40 border border-zinc-200 bg-white px-3 py-2 text-sm outline-none focus:border-violet-500"
              >
                <option :value="2">2 spaces</option>
                <option :value="4">4 spaces</option>
                <option :value="8">8 spaces</option>
              </select>
            </div>

            <div class="h-px bg-zinc-100"></div>

            <label class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">Word wrap</p>
                <p class="mt-1 text-xs text-zinc-500">
                  Wrap long lines inside the editor.
                </p>
              </div>

              <input
                v-model="settings.editor.wordWrap"
                type="checkbox"
                class="h-4 w-4 accent-violet-600"
              />
            </label>

            <div class="h-px bg-zinc-100"></div>

            <label class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">Minimap</p>
                <p class="mt-1 text-xs text-zinc-500">
                  Show a miniature overview of the source code.
                </p>
              </div>

              <input
                v-model="settings.editor.minimap"
                type="checkbox"
                class="h-4 w-4 accent-violet-600"
              />
            </label>
          </div>
        </section>

        <!-- Processing -->
        <section
          id="processing"
          class="border border-zinc-200 bg-white"
        >
          <div class="flex items-start gap-3 border-b border-zinc-200 px-6 py-5">
            <div class="mt-0.5 text-violet-600">
              <Cpu :size="19" />
            </div>

            <div>
              <h2 class="text-sm font-semibold text-zinc-900">
                Processing
              </h2>
              <p class="mt-1 text-xs text-zinc-500">
                Control how Ikazuchi processes your files.
              </p>
            </div>
          </div>

          <div class="space-y-5 px-6 py-5">
            <label class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">
                  Preserve original files
                </p>
                <p class="mt-1 text-xs text-zinc-500">
                  Keep the source file unchanged during optimization.
                </p>
              </div>

              <input
                v-model="settings.processing.preserveOriginal"
                type="checkbox"
                class="h-4 w-4 accent-violet-600"
              />
            </label>

            <div class="h-px bg-zinc-100"></div>

            <label class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">
                  Create backup
                </p>
                <p class="mt-1 text-xs text-zinc-500">
                  Create a backup before overwriting an existing file.
                </p>
              </div>

              <input
                v-model="settings.processing.createBackup"
                type="checkbox"
                class="h-4 w-4 accent-violet-600"
              />
            </label>

            <div class="h-px bg-zinc-100"></div>

            <div class="flex items-center justify-between gap-6">
              <div>
                <p class="text-sm font-medium text-zinc-800">
                  Maximum file size
                </p>
                <p class="mt-1 text-xs text-zinc-500">
                  Maximum file size allowed for processing.
                </p>
              </div>

              <div class="flex items-center gap-2">
                <input
                  v-model.number="settings.processing.maxFileSize"
                  type="number"
                  min="1"
                  max="500"
                  class="w-20 border border-zinc-200 px-3 py-2 text-right font-mono text-sm outline-none focus:border-violet-500"
                />
                <span class="text-xs text-zinc-500">MB</span>
              </div>
            </div>
          </div>
        </section>
      </div>

      <!-- Footer actions -->
      <div class="mt-8 flex flex-wrap items-center justify-between gap-4 border-t border-zinc-200 pt-6">
        <button
          type="button"
          class="inline-flex items-center gap-2 text-sm text-zinc-500 hover:text-zinc-800 disabled:opacity-50"
          :disabled="resetting || saving"
          @click="restoreDefaults"
        >
          <RotateCcw :size="15" />
          Restore defaults
        </button>

        <div class="flex items-center gap-4">
          <span
            v-if="saveStatus === 'saved'"
            class="inline-flex items-center gap-1.5 text-xs text-emerald-600"
          >
            <Check :size="14" />
            Settings saved
          </span>

          <button
            type="button"
            class="inline-flex items-center gap-2 bg-violet-600 px-4 py-2.5 text-sm font-medium text-white hover:bg-violet-700 disabled:cursor-not-allowed disabled:opacity-50"
            :disabled="saving || resetting"
            @click="saveSettings"
          >
            <LoaderCircle
              v-if="saving"
              :size="15"
              class="animate-spin"
            />
            <Save v-else :size="15" />

            {{ saving ? "Saving..." : "Save changes" }}
          </button>
        </div>
      </div>
    </template>
  </div>
</template>
