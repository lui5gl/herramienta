import { computed, onMounted, onUnmounted, ref } from "vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  createMacro,
  deleteMacro,
  exportMacro,
  getMacroStatus,
  importMacro,
  previewMacroImport,
  listMacros,
  onMacroError,
  onRecorded,
  onStatusChange,
  playMacro,
  saveMacro,
  startRecording,
  stopMacro,
} from "../api/macrosBridge";
import { MacroActivity, type Macro, type MacroStatus } from "../types/macro";

export type ErrorReporter = (title: string, error: unknown) => void;

/**
 * Estado del gestor de macros
 *
 * Sincroniza la lista y el estado del motor con el backend. Los fallos se
 * notifican mediante `reportError` y las acciones devuelven si tuvieron éxito.
 *
 * [Entrada]: Función para mostrar errores al usuario.
 * [Salida]: Estado reactivo y acciones sobre las macros.
 */
export function useMacros(reportError: ErrorReporter) {
  const macros = ref<Macro[]>([]);
  const selectedId = ref<number | null>(null);
  const status = ref<MacroStatus>({ state: MacroActivity.Idle });

  const selected = computed(() => macros.value.find((m) => m.id === selectedId.value) ?? null);
  const playingId = computed(() => (status.value.state === MacroActivity.Playing ? status.value.macroId : null));
  const busy = computed(() => status.value.state !== MacroActivity.Idle);

  async function refresh(): Promise<void> {
    macros.value = await listMacros();
    if (!macros.value.some((m) => m.id === selectedId.value)) {
      selectedId.value = macros.value[0]?.id ?? null;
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

  function save(item: Macro): Promise<boolean> {
    return attempt("No se pudo guardar la macro", async () => {
      const saved = await saveMacro(item);
      macros.value = macros.value.map((m) => (m.id === saved.id ? saved : m));
    });
  }

  function create(): Promise<boolean> {
    return attempt("No se pudo crear la macro", async () => {
      const created = await createMacro();
      macros.value = [...macros.value, created];
      selectedId.value = created.id;
    });
  }

  function remove(id: number): Promise<boolean> {
    return attempt("No se pudo eliminar la macro", async () => {
      await deleteMacro(id);
      await refresh();
    });
  }

  function record(recordMouseMoves: boolean): Promise<boolean> {
    return attempt("No se pudo iniciar la grabación", () => startRecording(recordMouseMoves));
  }

  function play(id: number): Promise<boolean> {
    return attempt("No se pudo reproducir la macro", () => playMacro(id));
  }

  function stop(): Promise<boolean> {
    return attempt("No se pudo detener la macro", stopMacro);
  }

  /** Errores para el diálogo que lo llama: se muestran junto al código. */
  async function importCode(code: string): Promise<void> {
    const imported = await importMacro(code);
    const exists = macros.value.some((m) => m.id === imported.id);
    macros.value = exists
      ? macros.value.map((m) => (m.id === imported.id ? imported : m))
      : [...macros.value, imported];
    selectedId.value = imported.id;
  }

  const unlisteners: Promise<UnlistenFn>[] = [];

  onMounted(() => {
    unlisteners.push(
      onStatusChange((next) => (status.value = next)),
      onRecorded(async (id) => {
        await attempt("No se pudo cargar la grabación", refresh);
        selectedId.value = id;
      }),
      onMacroError((message) => reportError("Error en la macro", message)),
    );
    void attempt("No se pudieron cargar las macros", async () => {
      const [, current] = await Promise.all([refresh(), getMacroStatus()]);
      status.value = current;
    });
  });

  onUnmounted(() => {
    for (const unlisten of unlisteners) {
      void unlisten.then((fn) => fn());
    }
  });

  return {
    macros,
    selectedId,
    selected,
    status,
    playingId,
    busy,
    create,
    save,
    remove,
    record,
    play,
    stop,
    importCode,
    exportCode: exportMacro,
    previewImport: previewMacroImport,
  };
}
