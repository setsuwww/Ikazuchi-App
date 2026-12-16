<script setup>
import OverviewHero from "../components/overview/OverviewHero.vue";
import OverviewQuickActions from "../components/overview/OverviewQuickActions.vue";
import OverviewRecentActivity from "../components/overview/OverviewRecentActivity.vue";
</script>

<template>
  <section class="mx-auto w-full max-w-350 space-y-8 p-8">
    <OverviewHero />
    <OverviewQuickActions />
    <OverviewRecentActivity />
  </section>
</template>
