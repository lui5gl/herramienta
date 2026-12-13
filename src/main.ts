import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import { createApp, type Component } from "vue";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { PEN_WINDOW_LABEL } from "./pen";

// Import dinámico: cada ventana carga solo su componente y sus estilos globales.
function loadRoot(): Promise<Component> {
  if (getCurrentWebviewWindow().label === PEN_WINDOW_LABEL) {
    return import("./pen/components/PenOverlay.vue").then((m) => m.default);
  }
  return import("./launcher/components/LauncherFlyout.vue").then((m) => m.default);
}

loadRoot().then((root) => createApp(root).mount("#app"));
