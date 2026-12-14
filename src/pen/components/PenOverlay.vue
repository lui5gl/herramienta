<script setup lang="ts">
import { Presence } from "@ark-ui/vue/presence";
import { MousePointer2 } from "@lucide/vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import {
  PASSTHROUGH_SHORTCUT_KEYS,
  onPassthroughChange,
} from "../api/penBridge";
import {
  canvasContext,
  clearCanvas,
  constrainShapeEnd,
  drawStroke,
  fitCanvasToWindow,
  stabilize,
  widthFor,
} from "../canvas/strokeRenderer";
import { useLaserPointer } from "../composables/useLaserPointer";
import { providePenSession } from "../composables/usePenSession";
import {
  BOARD_COLORS,
  CURSOR_MIN_SIZE,
  ERASER_PREVIEW_COLOR,
  ICON_STROKE,
  PEN_PRESSURE_MIN,
  SHAPE_TOOLS,
  STABILIZED_TOOLS,
} from "../constants";
import { Board, PenTool, type Stroke, type StrokePoint } from "../types/pen";
import PenToolbar from "./PenToolbar.vue";
import ShortcutsDialog from "./ShortcutsDialog.vue";

const baseCanvas = ref<HTMLCanvasElement | null>(null);
const liveCanvas = ref<HTMLCanvasElement | null>(null);
const cursorEl = ref<HTMLDivElement | null>(null);
const cursorVisible = ref(false);

const {
  tool,
  color,
  width,
  board,
  strokesVisible,
  passthrough,
  helpOpen,
  isDrawing,
  history,
  toaster,
} = providePenSession(redrawAll);
const laser = useLaserPointer({ canvas: liveCanvas, color, width, isDrawing });

// Fuera de la reactividad: se actualiza en cada movimiento del puntero.
let current: Stroke | null = null;
let activePointerId: number | null = null;
let unlistenPassthrough: UnlistenFn | null = null;
/** Escucha el DPR actual: al mover la ventana a otro monitor cambia sin evento resize. */
let dprQuery: MediaQueryList | null = null;

const overlayStyle = computed(() =>
  board.value === Board.None || passthrough.value
    ? undefined
    : { background: BOARD_COLORS[board.value] },
);

const cursorVariant = computed(() =>
  tool.value === PenTool.Eraser || tool.value === PenTool.Highlighter
    ? tool.value
    : PenTool.Pen,
);

const cursorStyle = computed(() => {
  const size = Math.max(widthFor(tool.value, width.value), CURSOR_MIN_SIZE);
  return {
    width: `${size}px`,
    height: `${size}px`,
    margin: `${-size / 2}px 0 0 ${-size / 2}px`,
    "--cursor-color":
      tool.value === PenTool.Eraser ? ERASER_PREVIEW_COLOR : color.value,
  };
});

/*
|-------------------------------------------------------------------------------
| Lienzo
|-------------------------------------------------------------------------------
*/

function redrawAll(): void {
  const ctx = canvasContext(baseCanvas.value);
  if (!ctx) return;
  clearCanvas(ctx);
  for (const stroke of history.strokes) drawStroke(ctx, stroke);
}

function resizeCanvases(): void {
  for (const canvas of [baseCanvas.value, liveCanvas.value]) {
    if (canvas) fitCanvasToWindow(canvas);
  }
  redrawAll();
}

function watchPixelRatio(): void {
  dprQuery?.removeEventListener("change", onPixelRatioChange);
  dprQuery = window.matchMedia(`(resolution: ${window.devicePixelRatio}dppx)`);
  dprQuery.addEventListener("change", onPixelRatioChange);
}

function onPixelRatioChange(): void {
  resizeCanvases();
  watchPixelRatio();
}

// El borrador actúa directamente sobre la capa base; el resto se previsualiza en la capa viva.
function renderCurrent(): void {
  if (!current) return;
  if (current.tool === PenTool.Eraser) {
    const ctx = canvasContext(baseCanvas.value);
    if (ctx) drawStroke(ctx, current);
    return;
  }
  const ctx = canvasContext(liveCanvas.value);
  if (!ctx) return;
  clearCanvas(ctx);
  drawStroke(ctx, current);
}

/*
|-------------------------------------------------------------------------------
| Entrada de puntero
|-------------------------------------------------------------------------------
*/

// clientX es fraccionario en PointerEvent; offsetX puede llegar redondeado y escalonar el trazo con escalado de Windows.
// El lienzo ocupa la ventana desde (0,0), así que coinciden.
function toPoint(event: PointerEvent): StrokePoint {
  const pressure =
    event.pointerType === "pen" ? PEN_PRESSURE_MIN + event.pressure : 1;
  return { x: event.clientX, y: event.clientY, pressure };
}

// Transform directo: evita re-render de Vue en cada movimiento del ratón.
function moveCursor(event: PointerEvent): void {
  if (cursorEl.value)
    cursorEl.value.style.transform = `translate(${event.clientX}px, ${event.clientY}px)`;
}

function onPointerDown(event: PointerEvent): void {
  if (activePointerId !== null || event.button !== 0) return;
  activePointerId = event.pointerId;
  (event.target as HTMLElement).setPointerCapture(event.pointerId);
  isDrawing.value = true;

  if (tool.value === PenTool.Laser) {
    laser.begin(event);
    return;
  }

  laser.stop();
  // Dibujar sobre trazos ocultos los volvería invisibles también para el usuario.
  strokesVisible.value = true;
  current = {
    tool: tool.value,
    color: color.value,
    width: width.value,
    points: [toPoint(event)],
  };
  renderCurrent();
}

function onPointerMove(event: PointerEvent): void {
  moveCursor(event);
  if (event.pointerId !== activePointerId) return;

  if (tool.value === PenTool.Laser && !current) {
    laser.extend(event);
    return;
  }

  if (!current) return;
  if (SHAPE_TOOLS.has(current.tool)) {
    const start = current.points[0];
    const end = toPoint(event);
    current.points = [
      start,
      event.shiftKey ? constrainShapeEnd(current.tool, start, end) : end,
    ];
  } else {
    const stabilized = STABILIZED_TOOLS.has(current.tool);
    for (const sample of event.getCoalescedEvents()) {
      const raw = toPoint(sample);
      current.points.push(
        stabilized
          ? stabilize(raw, current.points[current.points.length - 1])
          : raw,
      );
    }
  }
  renderCurrent();
}

function onPointerUp(event: PointerEvent): void {
  if (event.pointerId !== activePointerId) return;
  if (current) {
    // La estabilización va por detrás del puntero: el trazo termina donde se soltó.
    if (STABILIZED_TOOLS.has(current.tool) && current.points.length > 1)
      current.points.push(toPoint(event));
    const liveCtx = canvasContext(liveCanvas.value);
    if (liveCtx) clearCanvas(liveCtx);
    if (current.tool !== PenTool.Eraser) {
      const baseCtx = canvasContext(baseCanvas.value);
      if (baseCtx) drawStroke(baseCtx, current);
    }
    history.commit(current);
    current = null;
  }
  activePointerId = null;
  isDrawing.value = false;
}

onMounted(async () => {
  resizeCanvases();
  window.addEventListener("resize", resizeCanvases);
  watchPixelRatio();
  unlistenPassthrough = await onPassthroughChange((enabled) => {
    passthrough.value = enabled;
    if (enabled) cursorVisible.value = false;
  });
});

onBeforeUnmount(() => {
  window.removeEventListener("resize", resizeCanvases);
  dprQuery?.removeEventListener("change", onPixelRatioChange);
  unlistenPassthrough?.();
});
</script>

<template>
  <div
    class="overlay"
    :class="{ 'overlay--passthrough': passthrough }"
    :style="overlayStyle"
  >
    <canvas
      ref="baseCanvas"
      class="layer"
      :class="{ 'layer--hidden': !strokesVisible }"
    />
    <canvas
      ref="liveCanvas"
      class="layer layer--input"
      @pointerdown="onPointerDown"
      @pointermove="onPointerMove"
      @pointerup="onPointerUp"
      @pointercancel="onPointerUp"
      @pointerenter="cursorVisible = true"
      @pointerleave="cursorVisible = false"
    />

    <!-- Vista previa del pincel: tamaño y color reales en lugar del cursor del sistema -->
    <div
      v-show="cursorVisible && !passthrough"
      ref="cursorEl"
      class="cursor"
      :class="`cursor--${cursorVariant}`"
      :style="cursorStyle"
    />

    <Presence :present="passthrough" lazy-mount unmount-on-exit class="hint">
      <MousePointer2 :size="14" :stroke-width="ICON_STROKE" />
      <span>Modo trabajo</span>
      <span class="hint-sep" />
      <span class="keys">
        <kbd v-for="k in PASSTHROUGH_SHORTCUT_KEYS" :key="k">{{ k }}</kbd>
      </span>
      <span>para dibujar</span>
    </Presence>

    <PenToolbar />
    <ShortcutsDialog v-model:open="helpOpen" />
    <ErrorToaster :toaster="toaster" />
  </div>
</template>

<style>
/* Globales: barra, paneles y tooltips teletransportados a body comparten el tema */
:root {
  --accent: #4cc2ff;
  --accent-gradient: linear-gradient(135deg, #ff5f6d, #c42b9c);
  /* Base oscura densa: la barra flota sobre cualquier fondo, incluidos los muy claros */
  --surface:
    linear-gradient(
      135deg,
      rgba(255, 255, 255, 0.08),
      rgba(255, 255, 255, 0.01)
    ),
    rgba(16, 16, 22, 0.92);
  /* Paneles con texto y controles finos: casi opacos para no lavarse sobre fondos claros */
  --surface-solid:
    linear-gradient(180deg, rgba(255, 255, 255, 0.05), rgba(255, 255, 255, 0)),
    rgb(22, 22, 29);
  --glass-border: rgba(255, 255, 255, 0.18);
  --glass-highlight: rgba(255, 255, 255, 0.28);
  --glass-blur: blur(28px) saturate(190%);
  --hairline: rgba(255, 255, 255, 0.14);
  --text: #fff;
  --text-muted: rgba(255, 255, 255, 0.68);
}

html,
body {
  margin: 0;
  height: 100%;
  overflow: hidden;
  background: transparent;
  font-family: "Geist Variable", "Segoe UI", sans-serif;
  font-size: 13px;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
  user-select: none;
}

/* Global en esta ventana: lo usan la barra, su tooltip y la ayuda teletransportados a body */
kbd {
  min-width: 18px;
  padding: 1px 5px;
  border: 1px solid rgba(255, 255, 255, 0.22);
  border-bottom-width: 2px;
  border-radius: 5px;
  background: rgba(255, 255, 255, 0.12);
  font-family: "Geist Mono Variable", monospace;
  font-size: 11px;
  text-align: center;
}
</style>

<style scoped>
/* Alfa mínimo para que la ventana transparente capture el puntero en toda su superficie */
.overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.01);
  box-shadow: inset 0 0 0 2px rgba(76, 194, 255, 0.55);
  transition: box-shadow 0.2s ease;
}

.overlay--passthrough {
  background: transparent;
  box-shadow: none;
}

.layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  touch-action: none;
}

.layer--input {
  cursor: none;
}

.layer--hidden {
  visibility: hidden;
}

/* ---------- Cursor de pincel ---------- */

.cursor {
  position: fixed;
  top: 0;
  left: 0;
  border-radius: 50%;
  pointer-events: none;
  will-change: transform;
  box-shadow:
    0 0 0 1px rgba(0, 0, 0, 0.55),
    0 0 0 2px rgba(255, 255, 255, 0.55);
}

.cursor--pen {
  background: var(--cursor-color);
}

.cursor--highlighter {
  background: color-mix(in srgb, var(--cursor-color) 40%, transparent);
}

.cursor--eraser {
  box-sizing: border-box;
  border: 1px dashed var(--cursor-color);
  background: rgba(255, 255, 255, 0.15);
}

/* ---------- Indicador de modo trabajo ---------- */

.hint {
  position: absolute;
  top: 16px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 7px 14px;
  border: 1px solid var(--glass-border);
  border-radius: 999px;
  background: var(--surface);
  backdrop-filter: var(--glass-blur);
  color: var(--text);
  font-size: 12px;
  opacity: 0.9;
  pointer-events: none;
  box-shadow:
    0 8px 24px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 var(--glass-highlight);
}

.hint-sep {
  width: 1px;
  height: 12px;
  background: var(--hairline);
}

.keys {
  display: flex;
  gap: 3px;
}

.hint[data-state="open"] {
  animation: slide-in 0.18s ease-out;
}

.hint[data-state="closed"] {
  animation: slide-out 0.18s ease-in;
}

@keyframes slide-in {
  from {
    opacity: 0;
    transform: translate(-50%, -6px);
  }
}

@keyframes slide-out {
  to {
    opacity: 0;
    transform: translate(-50%, -6px);
  }
}

/* ---------- Tema del aviso de error ---------- */

.overlay :deep(.toast) {
  gap: 10px;
  min-width: 280px;
  max-width: 420px;
  border: 1px solid rgba(255, 120, 120, 0.4);
  border-radius: 14px;
  background: linear-gradient(
    135deg,
    rgba(232, 17, 35, 0.55),
    rgba(196, 43, 28, 0.35)
  );
  backdrop-filter: blur(24px) saturate(180%);
  color: #fff;
  font-size: 12px;
  box-shadow:
    0 12px 32px rgba(0, 0, 0, 0.35),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.overlay :deep(.toast-desc) {
  opacity: 0.9;
}

.overlay :deep(.toast-close:hover) {
  background: rgba(255, 255, 255, 0.18);
}
</style>
