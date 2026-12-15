<script setup>
import { computed, ref } from "vue";
import { useRoute, RouterView } from "vue-router";

import AppSidebar from "../components/layout/AppSidebar.vue";
import AppHeader from "../components/layout/AppHeader.vue";

const route = useRoute();

const sidebarCollapsed = ref(false);

const pageTitle = computed(() => {
  return route.meta.title || "Ikazuchi";
});

function toggleSidebar() {
  sidebarCollapsed.value = !sidebarCollapsed.value;
}
</script>

<template>
  <div class="flex h-screen overflow-hidden bg-zinc-50 font-sans text-zinc-900">
    <AppSidebar
      :collapsed="sidebarCollapsed"
      @toggle="toggleSidebar"
    />

    <div class="flex min-w-0 flex-1 flex-col overflow-hidden">
      <AppHeader
        :title="pageTitle"
        @toggle-sidebar="toggleSidebar"
      />

      <main class="min-h-0 flex-1 overflow-y-auto">
        <RouterView />
      </main>
    </div>
  </div>
</template>
