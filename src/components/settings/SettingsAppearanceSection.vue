<script setup>
import { Palette } from "lucide-vue-next";
import SettingsSectionCard from "./SettingsSectionCard.vue";

defineProps({
  appearance: {
    type: Object,
    required: true,
  },
});

const themes = ["light", "dark"];
const accents = [
  { id: "violet", color: "#7c3aed" },
  { id: "sky", color: "#0284c7" },
];
const radii = ["sharp", "soft"];
</script>

<template>
  <SettingsSectionCard
    id="appearance"
    :icon="Palette"
    title="Appearance"
    description="Customize how Ikazuchi looks."
  >
    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Theme</p>
        <p class="mt-1 text-xs text-zinc-500">
          Choose your preferred interface theme.
        </p>
      </div>

      <div class="flex gap-2">
        <button
          v-for="theme in themes"
          :key="theme"
          type="button"
          :class="[
            'rounded-md border px-4 py-2 text-xs font-medium capitalize',
            appearance.theme === theme
              ? 'border-violet-500 bg-violet-50 text-violet-700'
              : 'border-zinc-200 text-zinc-500 hover:bg-zinc-50',
          ]"
          @click="appearance.theme = theme"
        >
          {{ theme }}
        </button>
      </div>
    </div>

    <div class="h-px bg-zinc-100" />

    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Accent color</p>
        <p class="mt-1 text-xs text-zinc-500">
          Choose your primary interface color.
        </p>
      </div>

      <div class="flex gap-2">
        <button
          v-for="accent in accents"
          :key="accent.id"
          type="button"
          :class="[
            'flex items-center gap-2 rounded-md border px-3 py-2 text-xs font-medium capitalize',
            appearance.accentColor === accent.id
              ? 'border-zinc-400 bg-zinc-50 text-zinc-900'
              : 'border-zinc-200 text-zinc-500',
          ]"
          @click="appearance.accentColor = accent.id"
        >
          <span
            class="size-3 rounded-full"
            :style="{ backgroundColor: accent.color }"
          />
          {{ accent.id }}
        </button>
      </div>
    </div>

    <div class="h-px bg-zinc-100" />

    <div class="flex items-center justify-between gap-6">
      <div>
        <p class="text-sm font-medium text-zinc-800">Corner style</p>
        <p class="mt-1 text-xs text-zinc-500">
          Adjust the roundness of interface elements.
        </p>
      </div>

      <div class="flex gap-2">
        <button
          v-for="radius in radii"
          :key="radius"
          type="button"
          :class="[
            'border px-4 py-2 text-xs font-medium capitalize',
            appearance.radius === radius
              ? 'border-violet-500 bg-violet-50 text-violet-700'
              : 'border-zinc-200 text-zinc-500',
          ]"
          :style="{ borderRadius: radius === 'sharp' ? '2px' : '12px' }"
          @click="appearance.radius = radius"
        >
          {{ radius }}
        </button>
      </div>
    </div>
  </SettingsSectionCard>
</template>
