import { readonly, ref, type Ref } from "vue";
import type { Stroke } from "../types/pen";

export interface StrokeHistory {
  readonly strokes: readonly Stroke[];
  readonly undoCount: Readonly<Ref<number>>;
  readonly redoCount: Readonly<Ref<number>>;
  commit(stroke: Stroke): void;
  undo(): void;
  redo(): void;
  clear(): void;
}

/**
 * Historial de trazos
 *
 * Mantiene los trazos fuera de la reactividad (se recorren en cada redibujado)
 * y expone solo los contadores que necesita la vista.
 *
 * [Entrada]: Callback que redibuja el lienzo tras deshacer, rehacer o limpiar.
 * [Salida]: Historial con pilas de deshacer/rehacer.
 */
export function useStrokeHistory(onChange: () => void): StrokeHistory {
  const strokes: Stroke[] = [];
  const redoStack: Stroke[] = [];
  const undoCount = ref(0);
  const redoCount = ref(0);

  function syncCounts(): void {
    undoCount.value = strokes.length;
    redoCount.value = redoStack.length;
  }

  // El trazo ya está pintado de forma incremental: no hace falta redibujar.
  function commit(stroke: Stroke): void {
    strokes.push(stroke);
    redoStack.length = 0;
    syncCounts();
  }

  function undo(): void {
    const stroke = strokes.pop();
    if (!stroke) return;
    redoStack.push(stroke);
    syncCounts();
    onChange();
  }

  function redo(): void {
    const stroke = redoStack.pop();
    if (!stroke) return;
    strokes.push(stroke);
    syncCounts();
    onChange();
  }

  function clear(): void {
    strokes.length = 0;
    redoStack.length = 0;
    syncCounts();
    onChange();
  }

  return {
    strokes,
    undoCount: readonly(undoCount),
    redoCount: readonly(redoCount),
    commit,
    undo,
    redo,
    clear,
  };
}
