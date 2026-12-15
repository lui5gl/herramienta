import { MouseButton, StepType } from "./types/macro";

// Límites espejo de src-tauri/src/macros/model.rs
export const MACRO_NAME_MAX_CHARS = 80;
export const MAX_WAIT_MS = 3_600_000;
export const SPEED_MIN = 0.1;
export const SPEED_MAX = 10;
export const REPEAT_MAX = 100_000;
export const START_DELAY_MAX_MS = 600_000;
export const TEXT_MAX_CHARS = 10_000;
export const KEY_COMBO_MAX_KEYS = 5;
export const CLICK_COUNT_MAX = 3;
/** Debe estar dentro de CAPTURE_DELAY_SECONDS en src-tauri/src/macros/commands.rs */
export const CURSOR_CAPTURE_SECONDS = 3;

/** Unidad de la rueda en Windows (WHEEL_DELTA) y máximo que cabe en i16. */
export const WHEEL_NOTCH = 120;
export const WHEEL_MAX_NOTCHES = 50;
/** Margen de coordenadas admitido: cubre configuraciones de varios monitores. */
export const COORD_LIMIT = 100_000;
export const DEFAULT_WAIT_MS = 500;

export const CLICK_COUNT_LABELS: Record<number, string> = { 1: "Clic", 2: "Doble clic", 3: "Triple clic" };

/** Debe coincidir con stop_shortcut() en src-tauri/src/macros/mod.rs */
export const STOP_SHORTCUT_KEYS = ["Ctrl", "Alt", "F12"] as const;

/** Pasos visibles antes de pedir más: las grabaciones con movimiento generan miles. */
export const STEP_PAGE_SIZE = 300;

export const SPEED_PRESETS = [0.25, 0.5, 1, 2, 4] as const;

export const MOUSE_BUTTON_LABELS: Record<MouseButton, string> = {
  [MouseButton.Left]: "izquierdo",
  [MouseButton.Right]: "derecho",
  [MouseButton.Middle]: "central",
  [MouseButton.X1]: "lateral 1",
  [MouseButton.X2]: "lateral 2",
};

export const STEP_TYPE_LABELS: Record<StepType, string> = {
  [StepType.Wait]: "Esperar",
  [StepType.KeyDown]: "Presionar tecla",
  [StepType.KeyUp]: "Soltar tecla",
  [StepType.MouseMove]: "Mover mouse",
  [StepType.MouseDown]: "Presionar botón",
  [StepType.MouseUp]: "Soltar botón",
  [StepType.Wheel]: "Rueda",
  [StepType.Text]: "Escribir texto",
  [StepType.KeyCombo]: "Presionar teclas",
  [StepType.Click]: "Clic",
};

export const ICON_SIZE = 14;
export const ICON_STROKE = 2;

/** Degradados para identificar cada macro de un vistazo (avatar y cabecera). */
// Tonos con contraste suficiente para texto blanco encima.
export const MACRO_ACCENTS: readonly (readonly [string, string])[] = [
  ["#3b82f6", "#7c3aed"],
  ["#e11d48", "#ea580c"],
  ["#059669", "#0891b2"],
  ["#c026d3", "#7c3aed"],
  ["#d97706", "#dc2626"],
  ["#0284c7", "#16a34a"],
];
