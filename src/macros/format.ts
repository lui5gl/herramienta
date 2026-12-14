import { MACRO_ACCENTS } from "./constants";
import { StepType, type Hotkey, type MacroStep } from "./types/macro";

const ARROW_LABELS: Record<string, string> = {
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
};

const SECONDS_PER_MINUTE = 60;
const MS_PER_SECOND = 1000;

/** Teclas de un atajo en orden de lectura, p. ej. ["Ctrl", "Shift", "A"]. */
export function hotkeyKeys(hotkey: Hotkey): string[] {
  const keys: string[] = [];
  if (hotkey.ctrl) keys.push("Ctrl");
  if (hotkey.alt) keys.push("Alt");
  if (hotkey.shift) keys.push("Shift");
  if (hotkey.meta) keys.push("Win");
  keys.push(codeLabel(hotkey.code));
  return keys;
}

/** Variables CSS con el degradado estable asignado a una macro. */
export function macroAccentVars(id: number): Record<string, string> {
  const [from, to] = MACRO_ACCENTS[Math.abs(id) % MACRO_ACCENTS.length];
  return { "--macro-a": from, "--macro-b": to };
}

export function macroInitial(name: string): string {
  return name.trim().charAt(0).toUpperCase() || "#";
}

function codeLabel(code: string): string {
  return ARROW_LABELS[code] ?? code.replace(/^(Key|Digit)/, "");
}

export function clampInt(raw: string, min: number, max: number, fallback: number): number {
  const parsed = Number.parseInt(raw, 10);
  return Number.isFinite(parsed) ? Math.min(Math.max(parsed, min), max) : fallback;
}

/** Motivo por el que un paso no se puede guardar; null si es válido. */
export function stepIssue(step: MacroStep): string | null {
  if (step.type === StepType.Text && step.text.length === 0) {
    return "Escribe el texto";
  }
  if (step.type === StepType.KeyCombo && step.keys.length === 0) {
    return "Añade al menos una tecla";
  }
  return null;
}

/** Duración total de las esperas, al ritmo grabado. */
export function macroDurationMs(steps: readonly MacroStep[]): number {
  return steps.reduce((total, step) => (step.type === StepType.Wait ? total + step.ms : total), 0);
}

export function formatDuration(ms: number): string {
  const seconds = ms / MS_PER_SECOND;
  if (seconds < SECONDS_PER_MINUTE) {
    return `${seconds.toFixed(1)} s`;
  }
  const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
  const rest = Math.round(seconds % SECONDS_PER_MINUTE);
  return `${minutes} min ${rest.toString().padStart(2, "0")} s`;
}
