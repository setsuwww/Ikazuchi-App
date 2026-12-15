import { createApp } from "vue";
import { createPinia } from "pinia";

import App from "./App.vue";
import router from "./router";
import { useAppSettings } from "./composables/useAppSettings";

import "./assets/styles/main.css";

async function bootstrap() {
  const app = createApp(App);

  app.use(createPinia());
  app.use(router);

  const { initAppSettings } = useAppSettings();

  try {
    await initAppSettings();
  } catch (error) {
    console.error("Failed to initialize settings:", error);
  }

  app.mount("#app");
}

bootstrap();
