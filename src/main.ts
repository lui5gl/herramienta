import "@fontsource-variable/geist";
import "@fontsource-variable/geist-mono";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { createApp, type Component } from "vue";
import { MACROS_WINDOW_LABEL } from "./macros";
import { PEN_WINDOW_LABEL } from "./pen";
import { SCRIPTS_WINDOW_LABEL } from "./scripts";

// Import dinámico: cada ventana carga solo su componente y sus estilos globales.
function loadRoot(): Promise<Component> {
  const label = getCurrentWebviewWindow().label;
  if (label === PEN_WINDOW_LABEL) {
    return import("./pen/components/PenOverlay.vue").then((m) => m.default);
  }
  if (label === MACROS_WINDOW_LABEL) {
    return import("./macros/components/MacrosWindow.vue").then(
      (m) => m.default,
    );
  }
  if (label === SCRIPTS_WINDOW_LABEL) {
    return import("./scripts/components/ScriptsWindow.vue").then(
      (m) => m.default,
    );
  }
  return import("./launcher/components/LauncherFlyout.vue").then(
    (m) => m.default,
  );
}

loadRoot().then((root) => createApp(root).mount("#app"));
