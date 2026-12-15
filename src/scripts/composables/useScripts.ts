import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  createScript,
  deleteScript,
  exportScript,
  importScript,
  lintScript,
  listRunningScripts,
  listScriptHistory,
  listScriptRuns,
  listScripts,
  onScriptFinished,
  onScriptOutput,
  previewScriptImport,
  saveScript,
  startScript,
  stopScript,
} from "../api/scriptsBridge";
import { OUTPUT_MAX_LINES } from "../constants";
import {
  RunState,
  type LintReport,
  type OutputLine,
  type Script,
  type ScriptFinished,
  type ScriptImportPreview,
  type ScriptLanguage,
  type ScriptRun,
  type ScriptRunRecord,
  type ScriptVersion,
} from "../types/script";

export type ErrorReporter = (title: string, error: unknown) => void;

/**
 * Estado del gestor de scripts
 *
 * Sincroniza la lista con el backend y acumula, por script, la salida en vivo
 * y el resultado de su ejecución en esta sesión de la ventana.
 *
 * [Entrada]: Función para mostrar errores al usuario.
 * [Salida]: Estado reactivo y acciones sobre los scripts.
 */
export function useScripts(reportError: ErrorReporter) {
  const scripts = ref<Script[]>([]);
  const selectedId = ref<number | null>(null);
  const runs = ref(new Map<number, ScriptRun>());
  /** Bitácora del script seleccionado; la de otros se descarta al cambiar. */
  const runRecords = ref<ScriptRunRecord[]>([]);

  const selected = computed(() => scripts.value.find((s) => s.id === selectedId.value) ?? null);
  const runningIds = computed(
    () => new Set([...runs.value].filter(([, run]) => run.state === RunState.Running).map(([id]) => id)),
  );

  async function refresh(): Promise<void> {
    scripts.value = await listScripts();
    if (!scripts.value.some((s) => s.id === selectedId.value)) {
      selectedId.value = scripts.value[0]?.id ?? null;
    }
  }

  async function attempt(title: string, action: () => Promise<void>): Promise<boolean> {
    try {
      await action();
      return true;
    } catch (e) {
      reportError(title, e);
      return false;
    }
  }

  async function loadRunRecords(id: number): Promise<void> {
    try {
      const records = await listScriptRuns(id);
      // Descarta la respuesta si el usuario ya cambió de script.
      if (selectedId.value === id) {
        runRecords.value = records;
      }
    } catch (e) {
      reportError("No se pudo cargar la bitácora", e);
    }
  }

  watch(selectedId, (id) => {
    runRecords.value = [];
    if (id !== null) {
      void loadRunRecords(id);
    }
  });

  function markRunning(id: number, startedAt: number): void {
    runs.value.set(id, { state: RunState.Running, startedAt, lines: [], droppedLines: 0 });
  }

  function upsert(script: Script): void {
    const exists = scripts.value.some((s) => s.id === script.id);
    scripts.value = exists
      ? scripts.value.map((s) => (s.id === script.id ? script : s))
      : [...scripts.value, script];
  }

  function appendLines(id: number, lines: OutputLine[]): void {
    const run = runs.value.get(id);
    if (!run) {
      return;
    }
    run.lines.push(...lines);
    const excess = run.lines.length - OUTPUT_MAX_LINES;
    if (excess > 0) {
      run.lines.splice(0, excess);
      run.droppedLines += excess;
    }
  }

  function finish({ scriptId, ...result }: ScriptFinished): void {
    const run = runs.value.get(scriptId);
    runs.value.set(scriptId, {
      state: RunState.Finished,
      startedAt: run?.startedAt ?? Date.now() - result.durationMs,
      lines: run?.lines ?? [],
      droppedLines: run?.droppedLines ?? 0,
      ...result,
    });
    // El backend anota la ejecución antes de avisar del final.
    if (scriptId === selectedId.value) {
      void loadRunRecords(scriptId);
    }
  }

  function create(language: ScriptLanguage): Promise<boolean> {
    return attempt("No se pudo crear el script", async () => {
      const created = await createScript(language);
      upsert(created);
      selectedId.value = created.id;
    });
  }

  function save(item: Script): Promise<boolean> {
    return attempt("No se pudo guardar el script", async () => {
      upsert(await saveScript(item.id, item.name, item.content));
    });
  }

  async function history(id: number): Promise<ScriptVersion[]> {
    try {
      return await listScriptHistory(id);
    } catch (e) {
      reportError("No se pudo cargar el historial", e);
      return [];
    }
  }

  /** Errores para el diálogo que lo llama: se muestran junto al código. */
  function exportCode(id: number): Promise<string> {
    return exportScript(id);
  }

  function previewImport(code: string): Promise<ScriptImportPreview> {
    return previewScriptImport(code);
  }

  async function importCode(code: string): Promise<void> {
    const imported = await importScript(code);
    upsert(imported);
    selectedId.value = imported.id;
  }

  function remove(id: number): Promise<boolean> {
    return attempt("No se pudo eliminar el script", async () => {
      await deleteScript(id);
      runs.value.delete(id);
      await refresh();
    });
  }

  async function run(id: number): Promise<boolean> {
    // Antes de invocar: la salida puede llegar antes de que el comando responda.
    markRunning(id, Date.now());
    const started = await attempt("No se pudo ejecutar el script", async () => {
      const script = await startScript(id);
      upsert(script);
      const run = runs.value.get(id);
      if (run && script.lastRunAt !== null) {
        run.startedAt = script.lastRunAt;
      }
    });
    if (!started) {
      runs.value.delete(id);
    }
    return started;
  }

  function stop(id: number): Promise<boolean> {
    return attempt("No se pudo detener el script", () => stopScript(id));
  }

  async function lint(language: ScriptLanguage, content: string): Promise<LintReport | null> {
    try {
      return await lintScript(language, content);
    } catch (e) {
      reportError("No se pudo revisar el script", e);
      return null;
    }
  }

  const unlisteners: Promise<UnlistenFn>[] = [];

  onMounted(() => {
    unlisteners.push(
      onScriptOutput(({ scriptId, lines }) => appendLines(scriptId, lines)),
      onScriptFinished(finish),
    );
    void attempt("No se pudieron cargar los scripts", async () => {
      const [, running] = await Promise.all([refresh(), listRunningScripts()]);
      // Siguen en marcha desde una apertura anterior de la ventana: su salida previa se perdió.
      for (const { scriptId, startedAt } of running) {
        if (!runs.value.has(scriptId)) {
          markRunning(scriptId, startedAt);
        }
      }
    });
  });

  onUnmounted(() => {
    for (const unlisten of unlisteners) {
      void unlisten.then((fn) => fn());
    }
  });

  return {
    scripts,
    selectedId,
    selected,
    runs,
    runRecords,
    runningIds,
    create,
    save,
    remove,
    run,
    stop,
    lint,
    history,
    exportCode,
    previewImport,
    importCode,
  };
}
