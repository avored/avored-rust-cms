import "./init";
import { appLayout } from "./layouts/AppLayout";

declare global {
  interface Window {
    appLayout: typeof appLayout;
  }
}

window.appLayout = appLayout;

if (window.Alpine) {
  window.Alpine.data("appLayout", appLayout);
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
