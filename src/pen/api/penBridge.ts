import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";

// Deben coincidir con src-tauri/src/pen
export const PEN_WINDOW_LABEL = "pen";
const OPEN_PEN_COMMAND = "open_pen";
const SET_PASSTHROUGH_COMMAND = "set_pen_passthrough";
const PASSTHROUGH_EVENT = "pen:passthrough";
export const PASSTHROUGH_SHORTCUT_KEYS = ["Ctrl", "Alt", "D"] as const;

export function openPen(): Promise<void> {
  return invoke<void>(OPEN_PEN_COMMAND);
}

export function setPassthrough(enabled: boolean): Promise<void> {
  return invoke<void>(SET_PASSTHROUGH_COMMAND, { enabled });
}

export function onPassthroughChange(handler: (enabled: boolean) => void): Promise<UnlistenFn> {
  return listen<unknown>(PASSTHROUGH_EVENT, ({ payload }) => {
    if (typeof payload !== "boolean") {
      throw new TypeError(`Evento ${PASSTHROUGH_EVENT} con payload no booleano: ${JSON.stringify(payload)}`);
    }
    handler(payload);
  });
}

export function closePenWindow(): Promise<void> {
  return getCurrentWebviewWindow().close();
}
