import { readonly, ref } from "vue";
import { captureCursorPosition } from "../api/macrosBridge";
import { CURSOR_CAPTURE_SECONDS } from "../constants";
import type { CursorPosition } from "../types/macro";

// Compartido: la ventana se oculta durante la captura, así que solo puede haber una a la vez.
const capturing = ref(false);
const error = ref<string | null>(null);

/**
 * Captura de posición del cursor
 *
 * [Salida]: Estado compartido y `capture`, que devuelve null si ya había una captura o falló.
 */
export function useCursorCapture() {
  async function capture(): Promise<CursorPosition | null> {
    if (capturing.value) {
      return null;
    }
    capturing.value = true;
    error.value = null;
    try {
      return await captureCursorPosition(CURSOR_CAPTURE_SECONDS);
    } catch (e) {
      error.value = String(e);
      return null;
    } finally {
      capturing.value = false;
    }
  }

  return { capturing: readonly(capturing), error: readonly(error), capture };
}
