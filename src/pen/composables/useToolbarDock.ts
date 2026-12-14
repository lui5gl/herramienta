import { computed, ref, watch, type CSSProperties, type Ref } from "vue";
import {
  DEFAULT_TOOLBAR_LAYOUT,
  loadToolbarLayout,
  saveToolbarLayout,
} from "../api/penPrefs";
import { TOOLBAR_CENTER_SNAP, TOOLBAR_MARGIN_PX } from "../constants";
import { DockEdge, type ToolbarLayout } from "../types/pen";

interface DragState {
  pointerId: number;
  /** Punto de agarre relativo a la esquina de la barra. */
  grabX: number;
  grabY: number;
  x: number;
  y: number;
  /** Puntero: decide el borde; el centro de una barra ancha no refleja la intención. */
  pointerX: number;
  pointerY: number;
  width: number;
  height: number;
}

export interface ToolbarDock {
  layout: Ref<ToolbarLayout>;
  vertical: Readonly<Ref<boolean>>;
  dragging: Readonly<Ref<boolean>>;
  /** Borde al que se acoplará la barra si se suelta ahora. */
  previewEdge: Readonly<Ref<DockEdge | null>>;
  style: Readonly<Ref<CSSProperties>>;
  onGripDown(event: PointerEvent): void;
  onGripMove(event: PointerEvent): void;
  onGripUp(event: PointerEvent): void;
  reset(): void;
}

const clamp01 = (value: number): number => Math.min(Math.max(value, 0), 1);

function nearestEdge(cx: number, cy: number): DockEdge {
  const distances: [DockEdge, number][] = [
    [DockEdge.Top, cy],
    [DockEdge.Bottom, window.innerHeight - cy],
    [DockEdge.Left, cx],
    [DockEdge.Right, window.innerWidth - cx],
  ];
  return distances.reduce((best, entry) =>
    entry[1] < best[1] ? entry : best,
  )[0];
}

/**
 * Acoplar barra a los bordes
 *
 * La barra se arrastra libremente por su asa y al soltarla se imanta al borde
 * más cercano, conservando su posición relativa a lo largo de él. La posición
 * acoplada se expresa solo en CSS (sin medir la barra), así sobrevive a cambios
 * de tamaño de la ventana y de orientación.
 *
 * [Entrada]: Elemento raíz de la barra.
 * [Salida]: Disposición persistida, estilo de posición y manejadores del asa.
 */
export function useToolbarDock(
  el: Readonly<Ref<HTMLElement | null>>,
): ToolbarDock {
  const layout = ref<ToolbarLayout>(loadToolbarLayout());
  const drag = ref<DragState | null>(null);

  watch(layout, saveToolbarLayout, { deep: true });

  const vertical = computed(
    () =>
      layout.value.edge === DockEdge.Left ||
      layout.value.edge === DockEdge.Right,
  );

  const previewEdge = computed(() =>
    drag.value ? nearestEdge(drag.value.pointerX, drag.value.pointerY) : null,
  );

  // left/top recorren el borde y `translate` compensa el propio tamaño: offset 0 pega al inicio, 1 al final.
  const style = computed<CSSProperties>(() => {
    if (drag.value)
      return {
        left: `${drag.value.x}px`,
        top: `${drag.value.y}px`,
        translate: "none",
      };
    const { edge, offset } = layout.value;
    const along = `calc(${TOOLBAR_MARGIN_PX}px + ${offset} * (100% - ${2 * TOOLBAR_MARGIN_PX}px))`;
    const shift = `${-offset * 100}%`;
    const margin = `${TOOLBAR_MARGIN_PX}px`;
    switch (edge) {
      case DockEdge.Top:
        return { top: margin, left: along, translate: `${shift} 0` };
      case DockEdge.Bottom:
        return { bottom: margin, left: along, translate: `${shift} 0` };
      case DockEdge.Left:
        return { left: margin, top: along, translate: `0 ${shift}` };
      case DockEdge.Right:
        return { right: margin, top: along, translate: `0 ${shift}` };
    }
  });

  function onGripDown(event: PointerEvent): void {
    const rect = el.value?.getBoundingClientRect();
    if (!rect || event.button !== 0) return;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    drag.value = {
      pointerId: event.pointerId,
      grabX: event.clientX - rect.left,
      grabY: event.clientY - rect.top,
      x: rect.left,
      y: rect.top,
      pointerX: event.clientX,
      pointerY: event.clientY,
      width: rect.width,
      height: rect.height,
    };
  }

  function onGripMove(event: PointerEvent): void {
    const state = drag.value;
    if (!state || event.pointerId !== state.pointerId) return;
    state.pointerX = event.clientX;
    state.pointerY = event.clientY;
    state.x = Math.min(
      Math.max(event.clientX - state.grabX, 0),
      window.innerWidth - state.width,
    );
    state.y = Math.min(
      Math.max(event.clientY - state.grabY, 0),
      window.innerHeight - state.height,
    );
  }

  function onGripUp(event: PointerEvent): void {
    const state = drag.value;
    if (!state || event.pointerId !== state.pointerId) return;
    const cx = state.x + state.width / 2;
    const cy = state.y + state.height / 2;
    const edge = nearestEdge(state.pointerX, state.pointerY);
    const horizontal = edge === DockEdge.Top || edge === DockEdge.Bottom;
    const span =
      (horizontal ? window.innerWidth : window.innerHeight) -
      2 * TOOLBAR_MARGIN_PX;
    // Misma orientación: conserva la posición exacta. Si gira, su tamaño cambia y solo se respeta el centro.
    const size = horizontal ? state.width : state.height;
    const start = (horizontal ? state.x : state.y) - TOOLBAR_MARGIN_PX;
    let offset =
      horizontal !== vertical.value && span > size
        ? clamp01(start / (span - size))
        : clamp01(((horizontal ? cx : cy) - TOOLBAR_MARGIN_PX) / span);
    if (Math.abs(offset - 0.5) < TOOLBAR_CENTER_SNAP) offset = 0.5;
    layout.value = { ...layout.value, edge, offset };
    drag.value = null;
  }

  function reset(): void {
    layout.value = {
      ...DEFAULT_TOOLBAR_LAYOUT,
      collapsed: layout.value.collapsed,
    };
  }

  return {
    layout,
    vertical,
    dragging: computed(() => drag.value !== null),
    previewEdge,
    style,
    onGripDown,
    onGripMove,
    onGripUp,
    reset,
  };
}
