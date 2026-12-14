<script setup lang="ts">
import { computed, type Component } from "vue";
import { useFormatHotkey, useHotkeys, type HotkeyOptions } from "@ark-ui/vue/hotkeys";
import { Presence } from "@ark-ui/vue/presence";
import { ToggleGroup } from "@ark-ui/vue/toggle-group";
import { Tooltip, useTooltip } from "@ark-ui/vue/tooltip";
import {
  Circle,
  Eraser,
  Eye,
  EyeOff,
  Highlighter,
  Keyboard,
  Minus,
  MousePointer2,
  MoveUpRight,
  PenLine,
  Redo2,
  Sparkles,
  Square,
  Trash2,
  Undo2,
  X,
} from "@lucide/vue";
import { PASSTHROUGH_SHORTCUT_KEYS } from "../api/penBridge";
import { BOARD_COLORS, ICON_SIZE, ICON_STROKE, PEN_COLOR_LABELS, PEN_COLORS, PEN_WIDTHS } from "../constants";
import { usePenSession } from "../composables/usePenSession";
import { Board, HotkeyCategory, PenTool, type BoardSurface } from "../types/pen";

const { tool, color, width, board, strokesVisible, passthrough, helpOpen, isDrawing, history, setBoard, toggleStrokes, enterWorkMode, closeOverlay } =
  usePenSession();
const { undoCount, redoCount, undo, redo, clear } = history;

/*
|-------------------------------------------------------------------------------
| Definición de botones y comandos
|-------------------------------------------------------------------------------
*/

interface ToolButton {
  tool: PenTool;
  label: string;
  hotkey: string;
  icon: Component;
}

enum ToolbarAction {
  Undo = "undo",
  Redo = "redo",
  Clear = "clear",
  Visibility = "visibility",
  WorkMode = "work-mode",
  Help = "help",
  Close = "close",
}

interface ToolbarTip {
  label: string;
  hotkey?: string;
}

interface ActionCommand {
  id: ToolbarAction;
  label: string;
  hotkey: string;
  action: () => void;
}

const drawTools: ToolButton[] = [
  { tool: PenTool.Pen, label: "Lápiz", hotkey: "P", icon: PenLine },
  { tool: PenTool.Highlighter, label: "Resaltador", hotkey: "H", icon: Highlighter },
  { tool: PenTool.Laser, label: "Puntero láser", hotkey: "K", icon: Sparkles },
  { tool: PenTool.Eraser, label: "Borrador", hotkey: "E", icon: Eraser },
];

const shapeTools: ToolButton[] = [
  { tool: PenTool.Line, label: "Línea (Shift: 45°)", hotkey: "L", icon: Minus },
  { tool: PenTool.Arrow, label: "Flecha (Shift: 45°)", hotkey: "A", icon: MoveUpRight },
  { tool: PenTool.Rectangle, label: "Rectángulo (Shift: cuadrado)", hotkey: "R", icon: Square },
  { tool: PenTool.Ellipse, label: "Elipse (Shift: círculo)", hotkey: "O", icon: Circle },
];

const toolButtons = [...drawTools, ...shapeTools];

const boardButtons: { board: BoardSurface; label: string; hotkey: string }[] = [
  { board: Board.White, label: "Pizarra blanca", hotkey: "B" },
  { board: Board.Black, label: "Pizarra negra", hotkey: "shift+B" },
];

const TOOLTIP_OPEN_DELAY_MS = 300;
const TOOLTIP_GUTTER_PX = 10;
const REDO_ALT_HOTKEY = "mod+shift+Z";
const WIDTH_UP_HOTKEY = "ArrowUp";
const WIDTH_DOWN_HOTKEY = "ArrowDown";
const HOTKEY_OPTIONS: HotkeyOptions = { preventDefault: true, requireReset: true };
// Con Shift el dígito se empareja por código físico: funciona igual en teclado español o inglés.
const colorHotkey = (index: number): string => String(index + 1);
const widthHotkey = (index: number): string => `shift+${index + 1}`;

const actionCommands: ActionCommand[] = [
  { id: ToolbarAction.Undo, label: "Deshacer", hotkey: "mod+Z", action: undo },
  { id: ToolbarAction.Redo, label: "Rehacer", hotkey: "mod+Y", action: redo },
  { id: ToolbarAction.Clear, label: "Limpiar", hotkey: "Delete", action: clear },
  { id: ToolbarAction.Visibility, label: "Ocultar/mostrar dibujos", hotkey: "V", action: toggleStrokes },
  {
    id: ToolbarAction.WorkMode,
    label: `Modo trabajo (volver: ${PASSTHROUGH_SHORTCUT_KEYS.join("+")})`,
    hotkey: "W",
    action: () => void enterWorkMode(),
  },
  { id: ToolbarAction.Help, label: "Atajos de teclado", hotkey: "?", action: () => (helpOpen.value = !helpOpen.value) },
  { id: ToolbarAction.Close, label: "Cerrar", hotkey: "Escape", action: () => void closeOverlay() },
];

/*
|-------------------------------------------------------------------------------
| Tooltip compartido
|-------------------------------------------------------------------------------
*/

// Las claves de herramienta, grosor, pizarra y acción no colisionan, así que comparten espacio de ids.
const tipId = (key?: string): string => `pen-tip:${key}`;
const toggleIds = { item: tipId };

const tips = new Map<string, ToolbarTip>([
  ...toolButtons.map((b): [string, ToolbarTip] => [b.tool, { label: b.label, hotkey: b.hotkey }]),
  ...PEN_COLORS.map((c, i): [string, ToolbarTip] => [c, { label: PEN_COLOR_LABELS[c], hotkey: colorHotkey(i) }]),
  ...PEN_WIDTHS.map((w, i): [string, ToolbarTip] => [String(w), { label: `Grosor ${w}px`, hotkey: widthHotkey(i) }]),
  ...boardButtons.map((b): [string, ToolbarTip] => [b.board, { label: b.label, hotkey: b.hotkey }]),
  ...actionCommands.map((c): [string, ToolbarTip] => [c.id, { label: c.label, hotkey: c.hotkey }]),
]);

// Un único tooltip con varios disparadores: se reposiciona sin cerrarse al pasar entre botones.
const tooltip = useTooltip({
  ids: { trigger: tipId },
  openDelay: TOOLTIP_OPEN_DELAY_MS,
  positioning: { placement: "bottom", gutter: TOOLTIP_GUTTER_PX, strategy: "fixed" },
});
const activeTip = computed(() => tips.get(tooltip.value.triggerValue ?? ""));
const formatHotkey = useFormatHotkey();

/*
|-------------------------------------------------------------------------------
| Atajos de teclado
|-------------------------------------------------------------------------------
*/

// Con la ayuda abierta solo responde su propio atajo; Escape lo gestiona el Dialog.
const drawingActive = (): boolean => !passthrough.value && !helpOpen.value;

function stepWidth(direction: 1 | -1): void {
  const index = PEN_WIDTHS.findIndex((w) => w === width.value);
  width.value = PEN_WIDTHS[Math.min(Math.max(index + direction, 0), PEN_WIDTHS.length - 1)];
}

function actionEnabled(id: ToolbarAction): () => boolean {
  switch (id) {
    case ToolbarAction.Help:
      return () => !passthrough.value;
    // El store escucha en captura, antes que el tooltip: Escape primero cierra el tooltip y solo después el overlay.
    case ToolbarAction.Close:
      return () => drawingActive() && !tooltip.value.open;
    default:
      return drawingActive;
  }
}

useHotkeys({
  commands: [
    ...toolButtons.map((b) => ({
      id: `tool-${b.tool}`,
      hotkey: b.hotkey,
      label: b.label,
      category: drawTools.includes(b) ? HotkeyCategory.Tools : HotkeyCategory.Shapes,
      action: () => {
        tool.value = b.tool;
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    })),
    ...PEN_COLORS.map((c, i) => ({
      id: `color-${i}`,
      hotkey: colorHotkey(i),
      label: PEN_COLOR_LABELS[c],
      category: HotkeyCategory.Color,
      action: () => {
        color.value = c;
      },
      enabled: () => drawingActive() && tool.value !== PenTool.Eraser,
      options: HOTKEY_OPTIONS,
    })),
    ...PEN_WIDTHS.map((w, i) => ({
      id: `width-${w}`,
      hotkey: widthHotkey(i),
      label: `${w}px`,
      category: HotkeyCategory.Width,
      action: () => {
        width.value = w;
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    })),
    {
      id: "width-up",
      hotkey: WIDTH_UP_HOTKEY,
      label: "Más grueso",
      category: HotkeyCategory.Width,
      action: () => stepWidth(1),
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
    {
      id: "width-down",
      hotkey: WIDTH_DOWN_HOTKEY,
      label: "Más fino",
      category: HotkeyCategory.Width,
      action: () => stepWidth(-1),
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
    ...boardButtons.map((b) => ({
      id: `board-${b.board}`,
      hotkey: b.hotkey,
      label: b.label,
      category: HotkeyCategory.Board,
      action: () => setBoard(board.value === b.board ? Board.None : b.board),
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    })),
    ...actionCommands.map((c) => ({
      id: c.id,
      hotkey: c.hotkey,
      label: c.label,
      category: HotkeyCategory.Actions,
      action: c.action,
      enabled: actionEnabled(c.id),
      options: HOTKEY_OPTIONS,
    })),
    {
      id: "redo-alt",
      hotkey: REDO_ALT_HOTKEY,
      label: "Rehacer",
      category: HotkeyCategory.Actions,
      action: redo,
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
  ],
});

/*
|-------------------------------------------------------------------------------
| Modelos de ToggleGroup
|-------------------------------------------------------------------------------
*/

// Adaptadores string[] ⇄ dominio: ToggleGroup trabaja con arrays de strings.
// Dos grupos comparten `tool`: el que no contiene la herramienta activa queda sin selección.
function toolGroupModel(group: ToolButton[]) {
  return computed<string[]>({
    get: () => (group.some((b) => b.tool === tool.value) ? [tool.value] : []),
    set: ([next]) => {
      const match = group.find((b) => b.tool === next);
      if (match) tool.value = match.tool;
    },
  });
}

const drawToolModel = toolGroupModel(drawTools);
const shapeToolModel = toolGroupModel(shapeTools);

const boardModel = computed<string[]>({
  get: () => (board.value === Board.None ? [] : [board.value]),
  set: ([next]) => setBoard(boardButtons.find((b) => b.board === next)?.board ?? Board.None),
});

const colorModel = computed<string[]>({
  get: () => [color.value],
  set: ([next]) => {
    const match = PEN_COLORS.find((c) => c === next);
    if (match) color.value = match;
  },
});

const widthModel = computed<string[]>({
  get: () => [String(width.value)],
  set: ([next]) => {
    const match = PEN_WIDTHS.find((w) => String(w) === next);
    if (match !== undefined) width.value = match;
  },
});
</script>

<template>
  <Tooltip.RootProvider :value="tooltip">
    <Presence
      :present="!passthrough"
      unmount-on-exit
      skip-animation-on-mount
      class="toolbar"
      :class="{ 'toolbar--dimmed': isDrawing }"
      @pointerdown.stop
    >
      <!-- Item y Trigger comparten elemento (asChild + ids) para tener un solo tab stop -->
      <ToggleGroup.Root v-model="drawToolModel" class="group" aria-label="Herramienta" :deselectable="false" :ids="toggleIds">
        <ToggleGroup.Item
          v-for="item in drawTools"
          :key="item.tool"
          :value="item.tool"
          class="icon-btn"
          :aria-label="item.label"
          as-child
        >
          <Tooltip.Trigger :value="item.tool">
            <component :is="item.icon" :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
        </ToggleGroup.Item>
      </ToggleGroup.Root>

      <ToggleGroup.Root v-model="shapeToolModel" class="group" aria-label="Formas" :deselectable="false" :ids="toggleIds">
        <ToggleGroup.Item
          v-for="item in shapeTools"
          :key="item.tool"
          :value="item.tool"
          class="icon-btn"
          :aria-label="item.label"
          as-child
        >
          <Tooltip.Trigger :value="item.tool">
            <component :is="item.icon" :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
        </ToggleGroup.Item>
      </ToggleGroup.Root>

      <ToggleGroup.Root
        v-model="colorModel"
        class="group"
        aria-label="Color"
        :deselectable="false"
        :disabled="tool === PenTool.Eraser"
        :ids="toggleIds"
      >
        <ToggleGroup.Item
          v-for="swatch in PEN_COLORS"
          :key="swatch"
          :value="swatch"
          class="swatch"
          :style="{ '--swatch': swatch }"
          :aria-label="PEN_COLOR_LABELS[swatch]"
          as-child
        >
          <Tooltip.Trigger :value="swatch" />
        </ToggleGroup.Item>
      </ToggleGroup.Root>

      <ToggleGroup.Root v-model="widthModel" class="group" aria-label="Grosor" :deselectable="false" :ids="toggleIds">
        <ToggleGroup.Item
          v-for="size in PEN_WIDTHS"
          :key="size"
          :value="String(size)"
          class="icon-btn"
          :aria-label="`Grosor ${size}px`"
          as-child
        >
          <Tooltip.Trigger :value="String(size)">
            <span
              class="dot"
              :style="{
                width: `${size + 2}px`,
                height: `${size + 2}px`,
                background: tool === PenTool.Eraser ? 'currentColor' : color,
              }"
            />
          </Tooltip.Trigger>
        </ToggleGroup.Item>
      </ToggleGroup.Root>

      <!-- Deseleccionable: pulsar la pizarra activa vuelve al escritorio transparente -->
      <div class="group">
        <ToggleGroup.Root v-model="boardModel" class="group-inner" aria-label="Pizarra" :ids="toggleIds">
          <ToggleGroup.Item
            v-for="item in boardButtons"
            :key="item.board"
            :value="item.board"
            class="icon-btn"
            :aria-label="item.label"
            as-child
          >
            <Tooltip.Trigger :value="item.board">
              <span class="board-chip" :style="{ background: BOARD_COLORS[item.board] }" />
            </Tooltip.Trigger>
          </ToggleGroup.Item>
        </ToggleGroup.Root>
        <Tooltip.Trigger
          :value="ToolbarAction.Visibility"
          class="icon-btn"
          :aria-label="strokesVisible ? 'Ocultar dibujos' : 'Mostrar dibujos'"
          :aria-pressed="!strokesVisible"
          :disabled="undoCount === 0"
          @click="toggleStrokes"
        >
          <component :is="strokesVisible ? Eye : EyeOff" :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
      </div>

      <div class="group">
        <Tooltip.Trigger :value="ToolbarAction.Undo" class="icon-btn" aria-label="Deshacer" :disabled="undoCount === 0" @click="undo">
          <Undo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
        <Tooltip.Trigger :value="ToolbarAction.Redo" class="icon-btn" aria-label="Rehacer" :disabled="redoCount === 0" @click="redo">
          <Redo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
        <Tooltip.Trigger :value="ToolbarAction.Clear" class="icon-btn" aria-label="Limpiar" :disabled="undoCount === 0" @click="clear">
          <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
      </div>

      <div class="group">
        <Tooltip.Trigger :value="ToolbarAction.WorkMode" class="icon-btn" aria-label="Modo trabajo" @click="enterWorkMode">
          <MousePointer2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
        <Tooltip.Trigger :value="ToolbarAction.Help" class="icon-btn" aria-label="Atajos de teclado" @click="helpOpen = true">
          <Keyboard :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
        <Tooltip.Trigger :value="ToolbarAction.Close" class="icon-btn icon-btn--danger" aria-label="Cerrar" @click="closeOverlay">
          <X :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
      </div>
    </Presence>

    <!-- Fuera de la barra: su transform y backdrop-filter rompen el posicionamiento fixed -->
    <Teleport to="body">
      <Tooltip.Positioner>
        <Tooltip.Content class="tip">
          <Tooltip.Arrow class="tip-arrow">
            <Tooltip.ArrowTip />
          </Tooltip.Arrow>
          <template v-if="activeTip">
            <span>{{ activeTip.label }}</span>
            <kbd v-if="activeTip.hotkey">{{ formatHotkey(activeTip.hotkey) }}</kbd>
          </template>
        </Tooltip.Content>
      </Tooltip.Positioner>
    </Teleport>
  </Tooltip.RootProvider>
</template>

<style scoped>
.toolbar {
  position: absolute;
  top: 16px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 7px;
  border: 1px solid var(--glass-border);
  border-radius: 18px;
  background: var(--surface);
  backdrop-filter: var(--glass-blur);
  color: var(--text);
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  box-shadow:
    0 12px 40px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 var(--glass-highlight),
    inset 0 -1px 0 rgba(0, 0, 0, 0.12);
  transition: opacity 0.18s ease;
}

.toolbar--dimmed {
  opacity: 0.25;
  pointer-events: none;
}

.group {
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 2px;
  border-radius: 13px;
  background: rgba(255, 255, 255, 0.05);
  box-shadow: inset 0 0 0 1px var(--hairline);
}

.group-inner {
  display: flex;
  align-items: center;
  gap: 2px;
}

.board-chip {
  width: 16px;
  height: 16px;
  border-radius: 4px;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.35);
}

.icon-btn {
  position: relative;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  padding: 0;
  border: 1px solid transparent;
  border-radius: 11px;
  background: transparent;
  color: inherit;
  cursor: pointer;
  transition:
    background-color 0.12s ease,
    border-color 0.12s ease,
    color 0.12s ease,
    transform 0.08s ease;
}

.icon-btn:hover:not(:disabled) {
  border-color: rgba(255, 255, 255, 0.14);
  background: rgba(255, 255, 255, 0.12);
}

.icon-btn:active:not(:disabled) {
  transform: scale(0.94);
}

/* aria-checked (selección única de ToggleGroup) y no data-state: con asChild el Trigger del tooltip también emite data-state */
.icon-btn[aria-checked="true"],
.icon-btn[aria-pressed="true"] {
  border-color: rgba(255, 255, 255, 0.3);
  background: linear-gradient(135deg, #ff5f6d, #c42b9c);
  color: #fff;
  box-shadow:
    0 4px 14px rgba(255, 95, 109, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

/* El punto de grosor usa el color del lápiz: un fondo de color lo ocultaría */
.icon-btn[aria-checked="true"]:has(.dot) {
  border-color: rgba(255, 255, 255, 0.45);
  background: rgba(255, 255, 255, 0.2);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25);
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: default;
}

.icon-btn--danger:hover:not(:disabled) {
  background: #c42b1c;
  color: #fff;
}

.icon-btn:focus-visible,
.swatch:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

.dot {
  border-radius: 50%;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.25);
}

.swatch {
  width: 22px;
  height: 22px;
  margin: 0 2px;
  padding: 0;
  border: none;
  border-radius: 50%;
  background: var(--swatch);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2);
  cursor: pointer;
  transition:
    transform 0.12s ease,
    box-shadow 0.12s ease;
}

.swatch:hover:not(:disabled) {
  transform: scale(1.12);
}

.swatch[data-state="on"] {
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.2),
    0 0 0 2px rgba(22, 22, 28, 0.7),
    0 0 0 4px #fff,
    0 0 12px color-mix(in srgb, var(--swatch) 70%, transparent);
}

.swatch:disabled {
  opacity: 0.25;
  cursor: default;
}

/* ---------- Tooltip (Ark UI) ---------- */

.tip {
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 10px;
  background: rgba(22, 22, 28, 0.55);
  backdrop-filter: blur(20px) saturate(180%);
  color: rgba(255, 255, 255, 0.95);
  font-size: 12px;
  white-space: nowrap;
  box-shadow:
    0 8px 24px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.22);
  transform-origin: var(--transform-origin);
}

/* display:flex anula el atributo hidden con el que Ark oculta el contenido cerrado */
.tip[hidden] {
  display: none;
}

.tip[data-state="open"] {
  animation: tip-in 0.12s ease-out;
}

.tip[data-state="closed"] {
  animation: tip-out 0.08s ease-in;
}

.tip-arrow {
  --arrow-size: 8px;
  --arrow-background: rgba(22, 22, 28, 0.55);
}

@keyframes tip-in {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
}

@keyframes tip-out {
  to {
    opacity: 0;
    transform: scale(0.96);
  }
}

/* ---------- Presence (Ark UI) ---------- */

.toolbar[data-state="open"] {
  animation: slide-in 0.18s ease-out;
}

.toolbar[data-state="closed"] {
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
</style>
