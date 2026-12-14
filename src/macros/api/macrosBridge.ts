import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  MacroActivity,
  type CursorPosition,
  type Macro,
  type MacroImportPreview,
  type MacroStatus,
} from "../types/macro";

// Deben coincidir con src-tauri/src/macros
export const MACROS_WINDOW_LABEL = "macros";
const STATUS_EVENT = "macros:status";
const RECORDED_EVENT = "macros:recorded";
const ERROR_EVENT = "macros:error";

export function openMacros(): Promise<void> {
  return invoke<void>("open_macros");
}

export function listMacros(): Promise<Macro[]> {
  return invoke<Macro[]>("list_macros");
}

export function createMacro(): Promise<Macro> {
  return invoke<Macro>("create_macro");
}

/** Oculta la ventana durante la cuenta atrás y devuelve dónde quedó el cursor. */
export function captureCursorPosition(delaySeconds: number): Promise<CursorPosition> {
  return invoke<CursorPosition>("capture_cursor_position", { delaySeconds });
}

export function saveMacro(item: Macro): Promise<Macro> {
  return invoke<Macro>("save_macro", { item });
}

export function deleteMacro(id: number): Promise<void> {
  return invoke<void>("delete_macro", { id });
}

export function startRecording(recordMouseMoves: boolean): Promise<void> {
  return invoke<void>("start_recording", { recordMouseMoves });
}

export function playMacro(id: number): Promise<void> {
  return invoke<void>("play_macro", { id });
}

export function stopMacro(): Promise<void> {
  return invoke<void>("stop_macro");
}

export async function getMacroStatus(): Promise<MacroStatus> {
  return parseStatus(await invoke<unknown>("get_macro_status"));
}

export function listRunningApps(): Promise<string[]> {
  return invoke<string[]>("list_running_apps");
}

/** Código de la versión guardada, sin atajo ni disparador. */
export function exportMacro(id: number): Promise<string> {
  return invoke<string>("export_macro", { id });
}

export function previewMacroImport(code: string): Promise<MacroImportPreview> {
  return invoke<MacroImportPreview>("preview_macro_import", { code });
}

export function importMacro(code: string): Promise<Macro> {
  return invoke<Macro>("import_macro", { code });
}

export function onStatusChange(handler: (status: MacroStatus) => void): Promise<UnlistenFn> {
  return listen<unknown>(STATUS_EVENT, ({ payload }) => handler(parseStatus(payload)));
}

export function onRecorded(handler: (id: number) => void): Promise<UnlistenFn> {
  return listen<unknown>(RECORDED_EVENT, ({ payload }) => {
    if (typeof payload !== "number") {
      throw new TypeError(`Evento ${RECORDED_EVENT} con payload no numérico: ${JSON.stringify(payload)}`);
    }
    handler(payload);
  });
}

export function onMacroError(handler: (message: string) => void): Promise<UnlistenFn> {
  return listen<unknown>(ERROR_EVENT, ({ payload }) => {
    if (typeof payload !== "string") {
      throw new TypeError(`Evento ${ERROR_EVENT} con payload no textual: ${JSON.stringify(payload)}`);
    }
    handler(payload);
  });
}

function parseStatus(payload: unknown): MacroStatus {
  if (typeof payload === "object" && payload !== null && "state" in payload) {
    switch (payload.state) {
      case MacroActivity.Idle:
        return { state: MacroActivity.Idle };
      case MacroActivity.Recording:
        return { state: MacroActivity.Recording };
      case MacroActivity.Playing:
        if ("macroId" in payload && typeof payload.macroId === "number") {
          return { state: MacroActivity.Playing, macroId: payload.macroId };
        }
    }
  }
  throw new TypeError(`Estado de macros inválido: ${JSON.stringify(payload)}`);
}
