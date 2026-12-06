import "./init";
import { setupPage } from "./misc/SetupPage";
import { collectionCreatePage } from "./collection/CollectionCreatePage";
import { collectionEditPage } from "./collection/CollectionEditPage";
import { collectionIndexPage } from "./collection/CollectionIndexPage";
import { appLayout } from "./layouts/AppLayout";

declare global {
  interface Window {
    setupPage: typeof setupPage;
    collectionCreatePage: typeof collectionCreatePage;
    collectionEditPage: typeof collectionEditPage;
    collectionIndexPage: typeof collectionIndexPage;
    appLayout: typeof appLayout;
  }
}

window.setupPage = setupPage;
window.collectionCreatePage = collectionCreatePage;
window.collectionEditPage = collectionEditPage;
window.collectionIndexPage = collectionIndexPage;
window.appLayout = appLayout;

if (window.Alpine) {
  window.Alpine.data("appLayout", appLayout);
  window.Alpine.data("setupPage", setupPage);
  window.Alpine.data("collectionIndexPage", collectionIndexPage);
  window.Alpine.data("collectionCreatePage", collectionCreatePage);
  window.Alpine.data("collectionEditPage", collectionEditPage);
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
