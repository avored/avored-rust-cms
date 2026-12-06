import "./init";
import { setupPage } from "./misc/SetupPage";
import { collectionCreatePage } from "./collection/CollectionCreatePage";
import { collectionEditPage } from "./collection/CollectionEditPage";
import { collectionIndexPage } from "./collection/CollectionIndexPage";
import { apiKeyIndexPage } from "./api_key/ApiKeyIndexPage";
import { apiKeyCreatePage } from "./api_key/ApiKeyCreatePage";
import { apiKeyEditPage } from "./api_key/ApiKeyEditPage";
import { appLayout } from "./layouts/AppLayout";
import { adminProfilePage } from "./admin/AdminProfilePage";
import { settingsPage } from "./admin/SettingsPage";

declare global {
  interface Window {
    setupPage: typeof setupPage;
    collectionCreatePage: typeof collectionCreatePage;
    collectionEditPage: typeof collectionEditPage;
    collectionIndexPage: typeof collectionIndexPage;
    apiKeyIndexPage: typeof apiKeyIndexPage;
    apiKeyCreatePage: typeof apiKeyCreatePage;
    apiKeyEditPage: typeof apiKeyEditPage;
    appLayout: typeof appLayout;
    adminProfilePage: typeof adminProfilePage;
    settingsPage: typeof settingsPage;
  }
}

window.setupPage = setupPage;
window.collectionCreatePage = collectionCreatePage;
window.collectionEditPage = collectionEditPage;
window.collectionIndexPage = collectionIndexPage;
window.apiKeyIndexPage = apiKeyIndexPage;
window.apiKeyCreatePage = apiKeyCreatePage;
window.apiKeyEditPage = apiKeyEditPage;
window.appLayout = appLayout;
window.adminProfilePage = adminProfilePage;
window.settingsPage = settingsPage;

if (window.Alpine) {
  window.Alpine.data("appLayout", appLayout);
  window.Alpine.data("setupPage", setupPage);
  window.Alpine.data("collectionIndexPage", collectionIndexPage);
  window.Alpine.data("collectionCreatePage", collectionCreatePage);
  window.Alpine.data("collectionEditPage", collectionEditPage);
  window.Alpine.data("apiKeyIndexPage", apiKeyIndexPage);
  window.Alpine.data("apiKeyCreatePage", apiKeyCreatePage);
  window.Alpine.data("apiKeyEditPage", apiKeyEditPage);
  window.Alpine.data("adminProfilePage", adminProfilePage);
  window.Alpine.data("settingsPage", settingsPage);
}

const initApp = () => {
  if (window.Alpine) {
    window.Alpine.start();
  }
  if (window.feather) {
    window.feather.replace();
  }
};

if ((window as any).leptos_hydrated) {
  initApp();
} else {
  window.addEventListener("leptos-hydrated", () => {
    initApp();
  }, { once: true });
}

// Fallback when DOM content is loaded
document.addEventListener("DOMContentLoaded", () => {
  if (window.feather) {
    window.feather.replace();
  }
});
