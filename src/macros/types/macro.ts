import type { ImportStatus, LocalCopy } from "../../shared/types/share";

// Contratos espejo de src-tauri/src/macros/model.rs y engine.rs

export enum StepType {
  Wait = "wait",
  KeyDown = "keyDown",
  KeyUp = "keyUp",
  MouseMove = "mouseMove",
  MouseDown = "mouseDown",
  MouseUp = "mouseUp",
  Wheel = "wheel",
  Text = "text",
  KeyCombo = "keyCombo",
  Click = "click",
}

export enum MouseButton {
  Left = "left",
  Right = "right",
  Middle = "middle",
  X1 = "x1",
  X2 = "x2",
}

export interface KeyStroke {
  vk: number;
  scan: number;
  extended: boolean;
}

/** Coordenadas en píxeles físicos del escritorio virtual. */
export type MacroStep =
  | { type: StepType.Wait; ms: number }
  | { type: StepType.KeyDown | StepType.KeyUp; key: KeyStroke }
  | { type: StepType.MouseMove; x: number; y: number }
  | { type: StepType.MouseDown | StepType.MouseUp; button: MouseButton; x: number; y: number }
  | { type: StepType.Wheel; delta: number; horizontal: boolean; x: number; y: number }
  | { type: StepType.Text; text: string }
  /** Se pulsan en orden y se sueltan en orden inverso. */
  | { type: StepType.KeyCombo; keys: KeyStroke[] }
  | { type: StepType.Click; button: MouseButton; x: number; y: number; count: number };

export interface CursorPosition {
  x: number;
  y: number;
}

/** `code` sigue KeyboardEvent.code (KeyA, Digit1, F5…). */
export interface Hotkey {
  ctrl: boolean;
  alt: boolean;
  shift: boolean;
  meta: boolean;
  code: string;
}

export interface AppTrigger {
  exeName: string;
  startDelayMs: number;
}

export interface PlaybackOptions {
  speed: number;
  /** 0 repite hasta detenerla. */
  repeatCount: number;
}

export interface Macro {
  id: number;
  /** Identidad estable entre equipos; la asigna el backend. */
  uuid: string;
  /** Aumenta con cada guardado; la asigna el backend. */
  revision: number;
  name: string;
  steps: MacroStep[];
  playback: PlaybackOptions;
  hotkey: Hotkey | null;
  appTrigger: AppTrigger | null;
}

export interface MacroImportPreview {
  name: string;
  stepCount: number;
  revision: number;
  status: ImportStatus;
  local: LocalCopy | null;
}

export enum MacroActivity {
  Idle = "idle",
  Recording = "recording",
  Playing = "playing",
}

export type MacroStatus =
  | { state: MacroActivity.Idle }
  | { state: MacroActivity.Recording }
  | { state: MacroActivity.Playing; macroId: number };
