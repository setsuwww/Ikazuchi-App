<script setup>
import { LoaderCircle } from "lucide-vue-next";
import { useAppSettings } from "../composables/useAppSettings";

import NoticeAlert from "../components/shared/NoticeAlert.vue";
import SettingsAppearanceSection from "../components/settings/SettingsAppearanceSection.vue";
import SettingsEditorSection from "../components/settings/SettingsEditorSection.vue";
import SettingsProcessingSection from "../components/settings/SettingsProcessingSection.vue";
import SettingsUpdatesSection from "../components/settings/SettingsUpdatesSection.vue";
import SettingsFooterActions from "../components/settings/SettingsFooterActions.vue";
import SettingsResetModal from "../components/settings/SettingsResetModal.vue";

const {
  settings,
  loading,
  saving,
  resetting,
  showResetModal,
  saveStatus,
  errorMessage,
  handleSaveSettings,
  openResetModal,
  closeResetModal,
  handleConfirmRestore,
} = useAppSettings({ autoLoad: true });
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
      <NoticeAlert
        v-if="errorMessage"
        class="mb-6"
        type="error"
        title="Settings error"
        :message="errorMessage"
      />

      <div class="space-y-8">
        <SettingsAppearanceSection :appearance="settings.appearance" />
        <SettingsEditorSection :editor="settings.editor" />
        <SettingsProcessingSection :processing="settings.processing" />
        <SettingsUpdatesSection :updates="settings.updates" />
      </div>

      <SettingsFooterActions
        :saving="saving"
        :resetting="resetting"
        :save-status="saveStatus"
        @restore="openResetModal"
        @save="handleSaveSettings"
      />
    </template>

    <SettingsResetModal
      :open="showResetModal"
      :resetting="resetting"
      @cancel="closeResetModal"
      @confirm="handleConfirmRestore"
    />
  </div>
</template>
