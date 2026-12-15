
import { createRouter, createWebHashHistory } from "vue-router";

const routes = [
  {
    path: "/",
    redirect: "/overview",
  },
  {
    path: "/overview",
    name: "overview",
    component: () => import("../views/OverviewPage.vue"),
    meta: {
      title: "Overview",
    },
  },
  {
    path: "/optimizer",
    name: "optimizer",
    component: () => import("../views/OptimizerPage.vue"),
    meta: {
      title: "Optimizer",
    },
  },
  {
    path: "/simplify",
    name: "simplify",
    component: () => import("../views/SimplifyPage.vue"),
    meta: {
      title: "Simplify",
    },
  },
  {
    path: "/components",
    name: "components",
    component: () => import("../views/ComponentsScannerPage.vue"),
    meta: {
      title: "Components",
    },
  },
  {
    path: "/history",
    name: "history",
    component: () => import("../views/HistoryPage.vue"),
    meta: {
      title: "History",
    },
  },
  {
    path: "/settings",
    name: "settings",
    component: () => import("../views/SettingsPage.vue"),
    meta: {
      title: "Settings",
    },
  },
  {
    path: "/:pathMatch(.*)*",
    redirect: "/overview",
  },
];

const router = createRouter({
  history: createWebHashHistory(),
  routes,
});

export default router;
