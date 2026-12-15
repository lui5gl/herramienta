import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  LintReport,
  RunningInfo,
  Script,
  ScriptFinished,
  ScriptImportPreview,
  ScriptLanguage,
  ScriptOutput,
  ScriptRunRecord,
  ScriptVersion,
} from "../types/script";

// Deben coincidir con src-tauri/src/scripts/mod.rs
export const SCRIPTS_WINDOW_LABEL = "scripts";
const OUTPUT_EVENT = "scripts:output";
const FINISHED_EVENT = "scripts:finished";

export function openScripts(): Promise<void> {
  return invoke<void>("open_scripts");
}

export function listScripts(): Promise<Script[]> {
  return invoke<Script[]>("list_scripts");
}

export function createScript(language: ScriptLanguage): Promise<Script> {
  return invoke<Script>("create_script", { language });
}

/** Solo nombre y código son editables; el backend sube la revisión y archiva la anterior. */
export function saveScript(id: number, name: string, content: string): Promise<Script> {
  return invoke<Script>("save_script", { id, name, content });
}

/** Versiones anteriores, de la más reciente a la más antigua. */
export function listScriptHistory(id: number): Promise<ScriptVersion[]> {
  return invoke<ScriptVersion[]>("list_script_history", { id });
}

/** Ejecuciones terminadas, de la más reciente a la más antigua. */
export function listScriptRuns(id: number): Promise<ScriptRunRecord[]> {
  return invoke<ScriptRunRecord[]>("list_script_runs", { id });
}

export function exportScript(id: number): Promise<string> {
  return invoke<string>("export_script", { id });
}

export function previewScriptImport(code: string): Promise<ScriptImportPreview> {
  return invoke<ScriptImportPreview>("preview_script_import", { code });
}

export function importScript(code: string): Promise<Script> {
  return invoke<Script>("import_script", { code });
}

export function deleteScript(id: number): Promise<void> {
  return invoke<void>("delete_script", { id });
}

export function listRunningScripts(): Promise<RunningInfo[]> {
  return invoke<RunningInfo[]>("list_running_scripts");
}

/**
 * Lanza la versión guardada y resuelve en cuanto arranca con el script actualizado
 * (`lastRunAt` = inicio); el final llega por `onScriptFinished`.
 */
export function startScript(id: number): Promise<Script> {
  return invoke<Script>("start_script", { id });
}

/** Mata el script y los procesos que haya lanzado. */
export function stopScript(id: number): Promise<void> {
  return invoke<void>("stop_script", { id });
}

/** Revisa el código sin ejecutarlo; admite borradores sin guardar. */
export function lintScript(language: ScriptLanguage, content: string): Promise<LintReport> {
  return invoke<LintReport>("lint_script", { language, content });
}

export function onScriptOutput(handler: (output: ScriptOutput) => void): Promise<UnlistenFn> {
  return listen<ScriptOutput>(OUTPUT_EVENT, ({ payload }) => handler(payload));
}

export function onScriptFinished(handler: (finished: ScriptFinished) => void): Promise<UnlistenFn> {
  return listen<ScriptFinished>(FINISHED_EVENT, ({ payload }) => handler(payload));
}
