import { createToaster, type CreateToasterReturn } from "@ark-ui/vue/toast";
import { inject, provide, ref, type InjectionKey, type Ref } from "vue";
import { closePenWindow, setPassthrough } from "../api/penBridge";
import { INK_BLACK, INK_WHITE, PEN_COLORS, PEN_WIDTHS } from "../constants";
import { Board, PenTool } from "../types/pen";
import { useStrokeHistory, type StrokeHistory } from "./useStrokeHistory";

export interface PenSession {
  tool: Ref<PenTool>;
  /** Hex `#rrggbb`: de la paleta o personalizado. */
  color: Ref<string>;
  width: Ref<number>;
  board: Ref<Board>;
  strokesVisible: Ref<boolean>;
  /** Modo trabajo: el ratón atraviesa la superposición hacia las ventanas de debajo. */
  passthrough: Ref<boolean>;
  helpOpen: Ref<boolean>;
  isDrawing: Ref<boolean>;
  history: StrokeHistory;
  toaster: CreateToasterReturn;
  setBoard(next: Board): void;
  toggleStrokes(): void;
  enterWorkMode(): Promise<void>;
  closeOverlay(): Promise<void>;
}

const PEN_SESSION_KEY: InjectionKey<PenSession> = Symbol("PenSession");

/**
 * Crear sesión de dibujo
 *
 * Estado compartido por la superposición y sus componentes hijos.
 *
 * [Entrada]: Callback que redibuja el lienzo cuando cambia el historial.
 * [Salida]: Sesión creada y provista a los descendientes.
 */
export function providePenSession(onHistoryChange: () => void): PenSession {
  const color = ref<string>(PEN_COLORS[0]);
  const board = ref(Board.None);
  const strokesVisible = ref(true);
  const toaster = createToaster({ placement: "bottom", gap: 8 });

  // Evita tinta invisible: sobre pizarra del mismo tono se cambia al color opuesto.
  function setBoard(next: Board): void {
    board.value = next;
    if (next === Board.Black && color.value === INK_BLACK)
      color.value = INK_WHITE;
    if (next === Board.White && color.value === INK_WHITE)
      color.value = INK_BLACK;
  }

  async function enterWorkMode(): Promise<void> {
    try {
      await setPassthrough(true);
    } catch (e) {
      toaster.error({
        title: "No se pudo activar el modo trabajo",
        description: String(e),
      });
    }
  }

  const session: PenSession = {
    tool: ref(PenTool.Pen),
    color,
    width: ref<number>(PEN_WIDTHS[1]),
    board,
    strokesVisible,
    passthrough: ref(false),
    helpOpen: ref(false),
    isDrawing: ref(false),
    history: useStrokeHistory(onHistoryChange),
    toaster,
    setBoard,
    toggleStrokes: () => {
      strokesVisible.value = !strokesVisible.value;
    },
    enterWorkMode,
    closeOverlay: closePenWindow,
  };
  provide(PEN_SESSION_KEY, session);
  return session;
}

export function usePenSession(): PenSession {
  const session = inject(PEN_SESSION_KEY);
  if (!session)
    throw new Error(
      "usePenSession requiere un ancestro que llame a providePenSession",
    );
  return session;
}
