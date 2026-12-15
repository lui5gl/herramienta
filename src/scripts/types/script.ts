import type { ImportStatus, LocalCopy } from "../../shared/types/share";

// Espejo de src-tauri/src/scripts/model.rs
export enum ScriptLanguage {
  Powershell = "powershell",
  Python = "python",
}

/** Fechas en milisegundos Unix. */
export interface Script {
  id: number;
  /** Identidad estable entre equipos para reconocer actualizaciones al importar. */
  uuid: string;
  name: string;
  language: ScriptLanguage;
  content: string;
  revision: number;
  createdAt: number;
  updatedAt: number;
  lastRunAt: number | null;
}

/** Estado guardado de un script antes de un cambio. */
export interface ScriptVersion {
  revision: number;
  name: string;
  content: string;
  savedAt: number;
}

/** Ejecución terminada, tal como la guarda la bitácora. */
export interface ScriptRunRecord {
  /** Milisegundos Unix. */
  startedAt: number;
  durationMs: number;
  /** `null` si Windows no informó código de salida. */
  exitCode: number | null;
  /** Terminada por el usuario. */
  killed: boolean;
  /** Revisión del script que se ejecutó. */
  revision: number;
}

export enum RunOutcome {
  Success = "success",
  Failed = "failed",
  Stopped = "stopped",
}

export interface RunningInfo {
  scriptId: number;
  startedAt: number;
}

export interface ScriptImportPreview {
  name: string;
  language: ScriptLanguage;
  revision: number;
  lineCount: number;
  status: ImportStatus;
  local: LocalCopy | null;
}

export enum OutputStream {
  Stdout = "stdout",
  Stderr = "stderr",
}

export interface OutputLine {
  stream: OutputStream;
  text: string;
}

export interface ScriptOutput {
  scriptId: number;
  lines: OutputLine[];
}

export interface ScriptFinished {
  scriptId: number;
  /** `null` si Windows no informó código de salida. */
  exitCode: number | null;
  durationMs: number;
  /** Terminado por el usuario. */
  killed: boolean;
}

export enum RunState {
  Running = "running",
  Finished = "finished",
}

interface RunBase {
  /** Milisegundos Unix. */
  startedAt: number;
  lines: OutputLine[];
  droppedLines: number;
}

/** Ejecución en la sesión actual de la ventana. */
export type ScriptRun =
  | ({ state: RunState.Running } & RunBase)
  | ({ state: RunState.Finished } & RunBase & Omit<ScriptFinished, "scriptId">);

export enum LintSeverity {
  Error = "error",
  Warning = "warning",
  Information = "information",
}

export interface LintDiagnostic {
  line: number;
  column: number;
  severity: LintSeverity;
  rule: string;
  message: string;
}

export interface LintReport {
  /** PSScriptAnalyzer está instalado; si no, solo se comprobó la sintaxis. */
  analyzerAvailable: boolean;
  diagnostics: LintDiagnostic[];
}
