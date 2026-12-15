import { RunOutcome, ScriptLanguage } from "./types/script";

// Límites espejo de src-tauri/src/scripts/model.rs
export const SCRIPT_NAME_MAX_CHARS = 80;
export const SCRIPT_CONTENT_MAX_CHARS = 1_000_000;

/** Líneas de salida conservadas por script: las más antiguas se descartan. */
export const OUTPUT_MAX_LINES = 5_000;

export const LANGUAGE_LABELS: Record<ScriptLanguage, string> = {
  [ScriptLanguage.Powershell]: "PowerShell",
  [ScriptLanguage.Python]: "Python",
};

export const RUN_OUTCOME_LABELS: Record<RunOutcome, string> = {
  [RunOutcome.Success]: "Correcto",
  [RunOutcome.Failed]: "Con error",
  [RunOutcome.Stopped]: "Detenido",
};

/** Orden de los grupos en la lista. */
export const LANGUAGE_ORDER: readonly ScriptLanguage[] = [ScriptLanguage.Powershell, ScriptLanguage.Python];

/** Cómo instalar el analizador opcional de cada lenguaje. */
export const ANALYZER_HINTS: Record<ScriptLanguage, { name: string; install: string }> = {
  [ScriptLanguage.Powershell]: {
    name: "PSScriptAnalyzer",
    install: "Install-Module PSScriptAnalyzer -Scope CurrentUser",
  },
  [ScriptLanguage.Python]: { name: "pyflakes", install: "py -m pip install pyflakes" },
};

export const ICON_SIZE = 14;
export const ICON_STROKE = 2;
