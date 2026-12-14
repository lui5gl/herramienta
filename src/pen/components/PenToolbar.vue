<script setup lang="ts">
import {
  useFormatHotkey,
  useHotkeys,
  type HotkeyOptions,
} from "@ark-ui/vue/hotkeys";
import { Popover } from "@ark-ui/vue/popover";
import { Presence } from "@ark-ui/vue/presence";
import { ToggleGroup } from "@ark-ui/vue/toggle-group";
import { Tooltip, useTooltip } from "@ark-ui/vue/tooltip";
import {
  Circle,
  Eraser,
  Eye,
  EyeOff,
  GripHorizontal,
  GripVertical,
  Highlighter,
  Keyboard,
  Maximize2,
  Minimize2,
  Minus,
  MousePointer2,
  MoveUpRight,
  PenLine,
  Presentation,
  Redo2,
  Sparkles,
  Square,
  Trash2,
  Undo2,
  X,
} from "@lucide/vue";
import {
  computed,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  watch,
  type Component,
  type ComponentPublicInstance,
} from "vue";
import { PASSTHROUGH_SHORTCUT_KEYS } from "../api/penBridge";
import { widthFor } from "../canvas/strokeRenderer";
import { usePenSession } from "../composables/usePenSession";
import { useToolbarDock } from "../composables/useToolbarDock";
import {
  BOARD_COLORS,
  HUD_DURATION_MS,
  ICON_SIZE,
  ICON_STROKE,
  PEN_COLOR_LABELS,
  PEN_COLORS,
  PEN_WIDTHS,
} from "../constants";
import {
  Board,
  DockEdge,
  HotkeyCategory,
  PenTool,
  type BoardOption,
  type HudMessage,
} from "../types/pen";
import BoardPanel from "./BoardPanel.vue";
import PenHud from "./PenHud.vue";
import StylePanel from "./StylePanel.vue";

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
  setBoard,
  toggleStrokes,
  enterWorkMode,
  closeOverlay,
} = usePenSession();
const { undoCount, redoCount, undo, redo, clear } = history;

/*
|-------------------------------------------------------------------------------
| Acople y modo compacto
|-------------------------------------------------------------------------------
*/

const toolbarRef = ref<ComponentPublicInstance | null>(null);
const toolbarEl = computed(() =>
  toolbarRef.value?.$el instanceof HTMLElement ? toolbarRef.value.$el : null,
);
const dock = useToolbarDock(toolbarEl);
const { vertical, dragging, previewEdge } = dock;

const collapsed = computed({
  get: () => dock.layout.value.collapsed,
  set: (value: boolean) => {
    dock.layout.value = { ...dock.layout.value, collapsed: value };
  },
});

// Tooltips y paneles se abren hacia el interior de la pantalla.
const INWARD_PLACEMENT = {
  [DockEdge.Top]: "bottom",
  [DockEdge.Bottom]: "top",
  [DockEdge.Left]: "right",
  [DockEdge.Right]: "left",
} as const;
const placement = computed(() => INWARD_PLACEMENT[dock.layout.value.edge]);
const orientation = computed(() =>
  vertical.value ? "vertical" : "horizontal",
);

const styleOpen = ref(false);
const boardOpen = ref(false);
const PANEL_GUTTER_PX = 14;
const panelPositioning = computed(() => ({
  placement: placement.value,
  gutter: PANEL_GUTTER_PX,
  strategy: "fixed" as const,
}));

/*
|-------------------------------------------------------------------------------
| Definición de botones y comandos
|-------------------------------------------------------------------------------
*/

interface ToolButton {
  tool: PenTool;
  label: string;
  /** Modificador opcional que se muestra en el tooltip. */
  hint?: string;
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
  Collapse = "collapse",
  Close = "close",
}

/** Disparadores del tooltip que no son herramientas ni acciones con atajo. */
enum ToolbarTrigger {
  Grip = "grip",
  Style = "style",
  Board = "board",
  Expand = "expand",
}

interface ToolbarTip {
  label: string;
  hint?: string;
  hotkey?: string;
}

type HudContent = Omit<HudMessage, "id">;

interface ActionCommand {
  id: ToolbarAction;
  label: string;
  hotkey: string;
  action: () => void;
  /** Confirmación visual al usarla por teclado; se evalúa tras ejecutar la acción. */
  hud?: () => HudContent;
}

const drawTools: ToolButton[] = [
  { tool: PenTool.Pen, label: "Lápiz", hotkey: "P", icon: PenLine },
  {
    tool: PenTool.Highlighter,
    label: "Resaltador",
    hotkey: "H",
    icon: Highlighter,
  },
  { tool: PenTool.Laser, label: "Puntero láser", hotkey: "K", icon: Sparkles },
  { tool: PenTool.Eraser, label: "Borrador", hotkey: "E", icon: Eraser },
];

const shapeTools: ToolButton[] = [
  {
    tool: PenTool.Line,
    label: "Línea",
    hint: "Shift: 45°",
    hotkey: "L",
    icon: Minus,
  },
  {
    tool: PenTool.Arrow,
    label: "Flecha",
    hint: "Shift: 45°",
    hotkey: "A",
    icon: MoveUpRight,
  },
  {
    tool: PenTool.Rectangle,
    label: "Rectángulo",
    hint: "Shift: cuadrado",
    hotkey: "R",
    icon: Square,
  },
  {
    tool: PenTool.Ellipse,
    label: "Elipse",
    hint: "Shift: círculo",
    hotkey: "O",
    icon: Circle,
  },
];

const toolButtons = [...drawTools, ...shapeTools];
const activeToolButton = computed(
  () => toolButtons.find((b) => b.tool === tool.value) ?? drawTools[0],
);

const boardOptions: BoardOption[] = [
  { board: Board.None, label: "Escritorio" },
  { board: Board.White, label: "Pizarra blanca", hotkey: "B" },
  { board: Board.Black, label: "Pizarra negra", hotkey: "shift+B" },
];
const boardShortcuts = boardOptions.filter(
  (o): o is BoardOption & { hotkey: string } => o.hotkey !== undefined,
);

const TOOLTIP_OPEN_DELAY_MS = 300;
const TOOLTIP_GUTTER_PX = 12;
const REDO_ALT_HOTKEY = "mod+shift+Z";
const WIDTH_UP_HOTKEY = "ArrowUp";
const WIDTH_DOWN_HOTKEY = "ArrowDown";
const HOTKEY_OPTIONS: HotkeyOptions = {
  preventDefault: true,
  requireReset: true,
};
// Con Shift el dígito se empareja por código físico: funciona igual en teclado español o inglés.
const colorHotkey = (index: number): string => String(index + 1);
const widthHotkey = (index: number): string => `shift+${index + 1}`;

const actionCommands: ActionCommand[] = [
  {
    id: ToolbarAction.Undo,
    label: "Deshacer",
    hotkey: "mod+Z",
    action: undo,
    hud: () => ({ label: "Deshacer", icon: Undo2 }),
  },
  {
    id: ToolbarAction.Redo,
    label: "Rehacer",
    hotkey: "mod+Y",
    action: redo,
    hud: () => ({ label: "Rehacer", icon: Redo2 }),
  },
  {
    id: ToolbarAction.Clear,
    label: "Limpiar",
    hotkey: "Delete",
    action: clear,
    hud: () => ({ label: "Lienzo limpio", icon: Trash2 }),
  },
  {
    id: ToolbarAction.Visibility,
    label: "Ocultar/mostrar dibujos",
    hotkey: "V",
    action: toggleStrokes,
    hud: () =>
      strokesVisible.value
        ? { label: "Dibujos visibles", icon: Eye }
        : { label: "Dibujos ocultos", icon: EyeOff },
  },
  {
    id: ToolbarAction.WorkMode,
    label: "Modo trabajo",
    hotkey: "W",
    action: () => void enterWorkMode(),
  },
  {
    id: ToolbarAction.Help,
    label: "Atajos de teclado",
    hotkey: "?",
    action: () => (helpOpen.value = !helpOpen.value),
  },
  {
    id: ToolbarAction.Collapse,
    label: "Compactar/expandir barra",
    hotkey: "T",
    action: () => (collapsed.value = !collapsed.value),
  },
  {
    id: ToolbarAction.Close,
    label: "Cerrar",
    hotkey: "Escape",
    action: () => void closeOverlay(),
  },
];

/*
|-------------------------------------------------------------------------------
| Tooltip compartido
|-------------------------------------------------------------------------------
*/

// Las claves de herramienta, disparador y acción no colisionan, así que comparten espacio de ids.
const tipId = (key?: string): string => `pen-tip:${key}`;
const toggleIds = { item: tipId };
// El Popover y el Tooltip comparten elemento disparador: ambos deben resolver el mismo id.
const styleIds = { trigger: tipId(ToolbarTrigger.Style) };
const boardIds = { trigger: tipId(ToolbarTrigger.Board) };

const tips = new Map<string, ToolbarTip>([
  ...toolButtons.map((b): [string, ToolbarTip] => [
    b.tool,
    { label: b.label, hint: b.hint, hotkey: b.hotkey },
  ]),
  ...actionCommands.map((c): [string, ToolbarTip] => [
    c.id,
    { label: c.label, hotkey: c.hotkey },
  ]),
  [
    ToolbarAction.WorkMode,
    {
      label: "Modo trabajo",
      hint: `volver: ${PASSTHROUGH_SHORTCUT_KEYS.join("+")}`,
      hotkey: "W",
    },
  ],
  [
    ToolbarTrigger.Grip,
    { label: "Arrastrar a cualquier borde", hint: "doble clic: centrar" },
  ],
  [
    ToolbarTrigger.Style,
    { label: "Color y grosor", hint: "1–8 · Shift+1–4 · ↑↓" },
  ],
  [ToolbarTrigger.Board, { label: "Fondo", hint: "B · Shift+B" }],
  [ToolbarTrigger.Expand, { label: "Expandir barra", hotkey: "T" }],
]);

// Un único tooltip con varios disparadores: se reposiciona sin cerrarse al pasar entre botones.
const tooltip = useTooltip(() => ({
  ids: { trigger: tipId },
  openDelay: TOOLTIP_OPEN_DELAY_MS,
  disabled: dragging.value,
  positioning: {
    placement: placement.value,
    gutter: TOOLTIP_GUTTER_PX,
    strategy: "fixed",
  },
}));
const activeTip = computed(() => tips.get(tooltip.value.triggerValue ?? ""));
const formatHotkey = useFormatHotkey();

/*
|-------------------------------------------------------------------------------
| Aviso de cambios por teclado (HUD)
|-------------------------------------------------------------------------------
*/

const hud = ref<HudMessage | null>(null);
const hudSide = computed(() =>
  dock.layout.value.edge === DockEdge.Bottom ? "top" : "bottom",
);
let hudSeq = 0;
let hudTimer: ReturnType<typeof setTimeout> | undefined;

function announce(content: HudContent): void {
  hud.value = { ...content, id: ++hudSeq };
  clearTimeout(hudTimer);
  hudTimer = setTimeout(() => (hud.value = null), HUD_DURATION_MS);
}

onBeforeUnmount(() => clearTimeout(hudTimer));

/*
|-------------------------------------------------------------------------------
| Indicador deslizante de herramienta activa
|-------------------------------------------------------------------------------
*/

interface IndicatorBox {
  x: number;
  y: number;
  w: number;
  h: number;
}

const toolGroupRef = ref<ComponentPublicInstance | null>(null);
const indicator = ref<IndicatorBox | null>(null);

function measureIndicator(): void {
  const root = toolGroupRef.value?.$el;
  const active =
    root instanceof HTMLElement
      ? root.querySelector<HTMLElement>('[aria-checked="true"]')
      : null;
  indicator.value = active
    ? {
        x: active.offsetLeft,
        y: active.offsetTop,
        w: active.offsetWidth,
        h: active.offsetHeight,
      }
    : null;
}

watch([tool, vertical, collapsed, passthrough], () =>
  nextTick(measureIndicator),
);
onMounted(measureIndicator);

const indicatorStyle = computed(() =>
  indicator.value
    ? {
        width: `${indicator.value.w}px`,
        height: `${indicator.value.h}px`,
        translate: `${indicator.value.x}px ${indicator.value.y}px`,
      }
    : { opacity: 0 },
);

/*
|-------------------------------------------------------------------------------
| Vista previa de tinta en los disparadores
|-------------------------------------------------------------------------------
*/

const ORB_DOT_MAX_PX = 14;
const ORB_DOT_MIN_PX = 3;
const inkDotSize = computed(
  () =>
    `${Math.min(Math.max(widthFor(PenTool.Pen, width.value), ORB_DOT_MIN_PX), ORB_DOT_MAX_PX)}px`,
);
const inkColor = computed(() =>
  tool.value === PenTool.Eraser ? "rgba(255, 255, 255, 0.6)" : color.value,
);

/*
|-------------------------------------------------------------------------------
| Atajos de teclado
|-------------------------------------------------------------------------------
*/

// Con la ayuda o un panel abiertos solo responde su propio teclado; Escape lo gestionan ellos.
const drawingActive = (): boolean =>
  !passthrough.value && !helpOpen.value && !styleOpen.value && !boardOpen.value;

const widthHud = (): HudContent => ({
  label: "Grosor",
  detail: `${width.value}px`,
  swatch: inkColor.value,
});

// El grosor es libre: las flechas saltan al siguiente preajuste en esa dirección.
function stepWidth(direction: 1 | -1): void {
  const next =
    direction > 0
      ? PEN_WIDTHS.find((w) => w > width.value)
      : [...PEN_WIDTHS].reverse().find((w) => w < width.value);
  if (next !== undefined) width.value = next;
}

function actionEnabled(id: ToolbarAction): () => boolean {
  switch (id) {
    case ToolbarAction.Help:
      return () => !passthrough.value && !styleOpen.value && !boardOpen.value;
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
      category: drawTools.includes(b)
        ? HotkeyCategory.Tools
        : HotkeyCategory.Shapes,
      action: () => {
        tool.value = b.tool;
        announce({ label: b.label, icon: b.icon });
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
        announce({ label: PEN_COLOR_LABELS[c], swatch: c });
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
        announce(widthHud());
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    })),
    {
      id: "width-up",
      hotkey: WIDTH_UP_HOTKEY,
      label: "Más grueso",
      category: HotkeyCategory.Width,
      action: () => {
        stepWidth(1);
        announce(widthHud());
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
    {
      id: "width-down",
      hotkey: WIDTH_DOWN_HOTKEY,
      label: "Más fino",
      category: HotkeyCategory.Width,
      action: () => {
        stepWidth(-1);
        announce(widthHud());
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
    ...boardShortcuts.map((o) => ({
      id: `board-${o.board}`,
      hotkey: o.hotkey,
      label: o.label,
      category: HotkeyCategory.Board,
      action: () => {
        setBoard(board.value === o.board ? Board.None : o.board);
        announce({
          label: board.value === Board.None ? "Escritorio" : o.label,
          icon: Presentation,
        });
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    })),
    ...actionCommands.map((c) => ({
      id: c.id,
      hotkey: c.hotkey,
      label: c.label,
      category: HotkeyCategory.Actions,
      action: () => {
        c.action();
        if (c.hud) announce(c.hud());
      },
      enabled: actionEnabled(c.id),
      options: HOTKEY_OPTIONS,
    })),
    {
      id: "redo-alt",
      hotkey: REDO_ALT_HOTKEY,
      label: "Rehacer",
      category: HotkeyCategory.Actions,
      action: () => {
        redo();
        announce({ label: "Rehacer", icon: Redo2 });
      },
      enabled: drawingActive,
      options: HOTKEY_OPTIONS,
    },
  ],
});

// Adaptador string[] ⇄ dominio: ToggleGroup trabaja con arrays de strings.
const toolModel = computed<string[]>({
  get: () => [tool.value],
  set: ([next]) => {
    const match = toolButtons.find((b) => b.tool === next);
    if (match) tool.value = match.tool;
  },
});
</script>

<template>
  <Tooltip.RootProvider :value="tooltip">
    <Presence
      ref="toolbarRef"
      :present="!passthrough"
      unmount-on-exit
      skip-animation-on-mount
      class="toolbar"
      :class="{
        'toolbar--vertical': vertical,
        'toolbar--dimmed': isDrawing,
        'toolbar--dragging': dragging,
        'toolbar--collapsed': collapsed,
      }"
      :style="dock.style.value"
      @pointerdown.stop
    >
      <!-- Asa: arrastrar acopla a cualquier borde; doble clic devuelve arriba al centro -->
      <Tooltip.Trigger
        :value="ToolbarTrigger.Grip"
        class="grip"
        aria-label="Mover barra"
        @pointerdown="dock.onGripDown"
        @pointermove="dock.onGripMove"
        @pointerup="dock.onGripUp"
        @pointercancel="dock.onGripUp"
        @dblclick="dock.reset"
      >
        <component
          :is="vertical ? GripHorizontal : GripVertical"
          :size="14"
          :stroke-width="2"
        />
      </Tooltip.Trigger>

      <!-- Compacta: solo la herramienta activa con su tinta -->
      <Tooltip.Trigger
        v-if="collapsed"
        :value="activeToolButton.tool"
        class="icon-btn icon-btn--current"
        :aria-label="`${activeToolButton.label}: expandir barra`"
        :style="{ '--ink': inkColor }"
        @click="collapsed = false"
      >
        <component
          :is="activeToolButton.icon"
          :size="ICON_SIZE"
          :stroke-width="ICON_STROKE"
        />
      </Tooltip.Trigger>

      <template v-else>
        <!-- Item y Trigger comparten elemento (asChild + ids) para tener un solo tab stop -->
        <ToggleGroup.Root
          ref="toolGroupRef"
          v-model="toolModel"
          class="group group--tools"
          aria-label="Herramienta"
          :deselectable="false"
          :orientation="orientation"
          :ids="toggleIds"
        >
          <span class="indicator" :style="indicatorStyle" aria-hidden="true" />
          <template v-for="(item, i) in toolButtons" :key="item.tool">
            <span
              v-if="i === drawTools.length"
              class="sep"
              aria-hidden="true"
            />
            <ToggleGroup.Item
              :value="item.tool"
              class="icon-btn"
              :aria-label="item.label"
              as-child
            >
              <Tooltip.Trigger :value="item.tool">
                <component
                  :is="item.icon"
                  :size="ICON_SIZE"
                  :stroke-width="ICON_STROKE"
                />
              </Tooltip.Trigger>
            </ToggleGroup.Item>
          </template>
        </ToggleGroup.Root>

        <div class="group">
          <Popover.Root
            v-model:open="styleOpen"
            :ids="styleIds"
            :positioning="panelPositioning"
            lazy-mount
            unmount-on-exit
          >
            <Popover.Trigger as-child>
              <Tooltip.Trigger
                :value="ToolbarTrigger.Style"
                class="icon-btn"
                aria-label="Color y grosor"
              >
                <span
                  class="orb"
                  :class="{ 'orb--eraser': tool === PenTool.Eraser }"
                  :style="{ '--ink': inkColor }"
                >
                  <span
                    class="orb-dot"
                    :style="{ width: inkDotSize, height: inkDotSize }"
                  />
                </span>
              </Tooltip.Trigger>
            </Popover.Trigger>
            <Teleport to="body">
              <Popover.Positioner>
                <Popover.Content class="popover">
                  <StylePanel />
                </Popover.Content>
              </Popover.Positioner>
            </Teleport>
          </Popover.Root>

          <Popover.Root
            v-model:open="boardOpen"
            :ids="boardIds"
            :positioning="panelPositioning"
            lazy-mount
            unmount-on-exit
          >
            <Popover.Trigger as-child>
              <Tooltip.Trigger
                :value="ToolbarTrigger.Board"
                class="icon-btn"
                :class="{ 'icon-btn--lit': board !== Board.None }"
                aria-label="Fondo"
              >
                <Presentation :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                <span
                  v-if="board !== Board.None"
                  class="board-pip"
                  :style="{ background: BOARD_COLORS[board] }"
                />
              </Tooltip.Trigger>
            </Popover.Trigger>
            <Teleport to="body">
              <Popover.Positioner>
                <Popover.Content class="popover">
                  <BoardPanel :options="boardOptions" />
                </Popover.Content>
              </Popover.Positioner>
            </Teleport>
          </Popover.Root>

          <Tooltip.Trigger
            :value="ToolbarAction.Visibility"
            class="icon-btn"
            :aria-label="strokesVisible ? 'Ocultar dibujos' : 'Mostrar dibujos'"
            :aria-pressed="!strokesVisible"
            :disabled="undoCount === 0"
            @click="toggleStrokes"
          >
            <component
              :is="strokesVisible ? Eye : EyeOff"
              :size="ICON_SIZE"
              :stroke-width="ICON_STROKE"
            />
          </Tooltip.Trigger>
        </div>

        <div class="group">
          <Tooltip.Trigger
            :value="ToolbarAction.Undo"
            class="icon-btn"
            aria-label="Deshacer"
            :disabled="undoCount === 0"
            @click="undo"
          >
            <Undo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
          <Tooltip.Trigger
            :value="ToolbarAction.Redo"
            class="icon-btn"
            aria-label="Rehacer"
            :disabled="redoCount === 0"
            @click="redo"
          >
            <Redo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
          <Tooltip.Trigger
            :value="ToolbarAction.Clear"
            class="icon-btn icon-btn--danger"
            aria-label="Limpiar"
            :disabled="undoCount === 0"
            @click="clear"
          >
            <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
        </div>

        <div class="group">
          <Tooltip.Trigger
            :value="ToolbarAction.WorkMode"
            class="icon-btn"
            aria-label="Modo trabajo"
            @click="enterWorkMode"
          >
            <MousePointer2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
          <Tooltip.Trigger
            :value="ToolbarAction.Help"
            class="icon-btn"
            aria-label="Atajos de teclado"
            @click="helpOpen = true"
          >
            <Keyboard :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Tooltip.Trigger>
        </div>
      </template>

      <div class="group group--bare">
        <Tooltip.Trigger
          :value="collapsed ? ToolbarTrigger.Expand : ToolbarAction.Collapse"
          class="icon-btn"
          :aria-label="collapsed ? 'Expandir barra' : 'Compactar barra'"
          @click="collapsed = !collapsed"
        >
          <component
            :is="collapsed ? Maximize2 : Minimize2"
            :size="16"
            :stroke-width="ICON_STROKE"
          />
        </Tooltip.Trigger>
        <Tooltip.Trigger
          :value="ToolbarAction.Close"
          class="icon-btn icon-btn--danger"
          aria-label="Cerrar"
          @click="closeOverlay"
        >
          <X :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Tooltip.Trigger>
      </div>
    </Presence>

    <!-- Borde al que se acoplará la barra al soltarla -->
    <Transition name="dock-preview">
      <div
        v-if="previewEdge"
        class="dock-preview"
        :class="`dock-preview--${previewEdge}`"
      />
    </Transition>

    <PenHud :message="hud" :side="hudSide" />

    <!-- Fuera de la barra: su transform y backdrop-filter rompen el posicionamiento fixed -->
    <Teleport to="body">
      <Tooltip.Positioner>
        <Tooltip.Content class="tip">
          <Tooltip.Arrow class="tip-arrow">
            <Tooltip.ArrowTip />
          </Tooltip.Arrow>
          <template v-if="activeTip">
            <span>{{ activeTip.label }}</span>
            <span v-if="activeTip.hint" class="tip-hint">{{
              activeTip.hint
            }}</span>
            <kbd v-if="activeTip.hotkey">{{
              formatHotkey(activeTip.hotkey)
            }}</kbd>
          </template>
        </Tooltip.Content>
      </Tooltip.Positioner>
    </Teleport>
  </Tooltip.RootProvider>
</template>

<style scoped>
/* Posición (left/top/right/bottom + translate) la fija useToolbarDock; transform queda libre para animar */
.toolbar {
  position: absolute;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px;
  border: 1px solid var(--glass-border);
  border-radius: 20px;
  background: var(--surface);
  backdrop-filter: var(--glass-blur);
  color: var(--text);
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.25);
  box-shadow:
    0 18px 50px rgba(0, 0, 0, 0.35),
    0 2px 6px rgba(0, 0, 0, 0.2),
    inset 0 1px 0 var(--glass-highlight),
    inset 0 -1px 0 rgba(0, 0, 0, 0.12);
  transition:
    opacity 0.18s ease,
    box-shadow 0.18s ease,
    transform 0.18s ease;
}

.toolbar--vertical {
  flex-direction: column;
}

.toolbar--dimmed {
  opacity: 0.25;
  pointer-events: none;
}

.toolbar--dragging {
  transform: scale(1.03);
  cursor: grabbing;
  box-shadow:
    0 28px 70px rgba(0, 0, 0, 0.45),
    0 0 0 1px rgba(255, 95, 109, 0.4),
    inset 0 1px 0 var(--glass-highlight);
}

/* ---------- Asa ---------- */

.grip {
  display: grid;
  place-items: center;
  align-self: stretch;
  width: 18px;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  cursor: grab;
  touch-action: none;
  transition:
    background-color 0.12s ease,
    color 0.12s ease;
}

.toolbar--vertical .grip {
  width: auto;
  height: 18px;
}

.grip:hover {
  background: rgba(255, 255, 255, 0.08);
  color: var(--text);
}

.toolbar--dragging .grip {
  cursor: grabbing;
}

/* ---------- Grupos ---------- */

.group {
  position: relative;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border-radius: 15px;
  background: rgba(255, 255, 255, 0.05);
  box-shadow: inset 0 0 0 1px var(--hairline);
}

.toolbar--vertical .group {
  flex-direction: column;
}

.group--bare {
  background: transparent;
  box-shadow: none;
}

.sep {
  flex-shrink: 0;
  width: 1px;
  height: 20px;
  margin: 0 3px;
  background: var(--hairline);
}

.toolbar--vertical .sep {
  width: 20px;
  height: 1px;
  margin: 3px 0;
}

/* Pastilla de selección compartida: se desliza hasta la herramienta activa */
.indicator {
  position: absolute;
  top: 0;
  left: 0;
  border-radius: 12px;
  background: var(--accent-gradient);
  box-shadow:
    0 6px 18px rgba(255, 95, 109, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
  pointer-events: none;
  transition:
    translate 0.28s cubic-bezier(0.3, 1.3, 0.5, 1),
    opacity 0.15s ease;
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
.icon-btn[aria-checked="true"] {
  color: #fff;
}

/* La herramienta activa la marca el indicador deslizante: sin fondo propio ni hover encima */
.group--tools .icon-btn[aria-checked="true"]:hover {
  border-color: transparent;
  background: transparent;
}

.icon-btn[aria-pressed="true"],
.icon-btn[aria-expanded="true"] {
  border-color: rgba(255, 255, 255, 0.22);
  background: rgba(255, 255, 255, 0.16);
}

.icon-btn--lit {
  color: #ffb1b8;
}

.icon-btn:disabled {
  opacity: 0.35;
  cursor: default;
}

.icon-btn--danger:hover:not(:disabled) {
  border-color: transparent;
  background: #c42b1c;
  color: #fff;
}

.icon-btn:focus-visible,
.grip:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 1px;
}

/* Modo compacto: la herramienta activa con un aro de la tinta actual */
.icon-btn--current {
  background: var(--accent-gradient);
  color: #fff;
  box-shadow:
    0 0 0 2px rgba(18, 18, 24, 0.85),
    0 0 0 4px var(--ink),
    0 6px 18px rgba(255, 95, 109, 0.4);
}

.icon-btn--current:hover:not(:disabled) {
  background: var(--accent-gradient);
  filter: brightness(1.1);
}

/* ---------- Orbe de estilo: aro de color + punto del grosor real ---------- */

.orb {
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  background:
    radial-gradient(circle, rgba(18, 18, 24, 0.95) 55%, transparent 57%),
    conic-gradient(
      from 0deg,
      var(--ink),
      color-mix(in srgb, var(--ink) 55%, #fff),
      var(--ink)
    );
  box-shadow:
    0 0 0 1px rgba(255, 255, 255, 0.25),
    0 0 12px color-mix(in srgb, var(--ink) 55%, transparent);
  transition: box-shadow 0.15s ease;
}

.orb-dot {
  border-radius: 50%;
  background: var(--ink);
  transition:
    width 0.15s ease,
    height 0.15s ease,
    background-color 0.15s ease;
}

.orb--eraser .orb-dot {
  box-sizing: border-box;
  border: 1px dashed var(--ink);
  background: transparent;
}

.board-pip {
  position: absolute;
  right: 5px;
  bottom: 5px;
  width: 8px;
  height: 8px;
  border-radius: 3px;
  box-shadow:
    0 0 0 1.5px rgba(18, 18, 24, 0.9),
    0 0 0 2.5px rgba(255, 255, 255, 0.6);
}

/* ---------- Paneles emergentes (Ark Popover) ---------- */

.popover {
  padding: 14px;
  border: 1px solid var(--glass-border);
  border-radius: 18px;
  background: var(--surface-solid);
  color: var(--text);
  outline: none;
  box-shadow:
    0 24px 60px rgba(0, 0, 0, 0.45),
    inset 0 1px 0 var(--glass-highlight);
  transform-origin: var(--transform-origin);
}

.popover[data-state="open"] {
  animation: pop-in 0.18s cubic-bezier(0.2, 1.2, 0.4, 1);
}

.popover[data-state="closed"] {
  animation: tip-out 0.1s ease-in;
}

@keyframes pop-in {
  from {
    opacity: 0;
    transform: scale(0.92);
  }
}

/* ---------- Vista previa de acople ---------- */

.dock-preview {
  position: absolute;
  border-radius: 999px;
  background: var(--accent-gradient);
  box-shadow: 0 0 24px 4px rgba(255, 95, 109, 0.55);
  pointer-events: none;
  transition: opacity 0.15s ease;
}

.dock-preview--top,
.dock-preview--bottom {
  left: 20%;
  right: 20%;
  height: 4px;
}

.dock-preview--top {
  top: 4px;
}

.dock-preview--bottom {
  bottom: 4px;
}

.dock-preview--left,
.dock-preview--right {
  top: 20%;
  bottom: 20%;
  width: 4px;
}

.dock-preview--left {
  left: 4px;
}

.dock-preview--right {
  right: 4px;
}

.dock-preview-enter-from,
.dock-preview-leave-to {
  opacity: 0;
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
  background: rgb(22, 22, 29);
  color: var(--text);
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
  --arrow-background: rgb(22, 22, 29);
}

.tip-hint {
  color: var(--text-muted);
  font-size: 11px;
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
    transform: scale(0.94);
  }
}

@keyframes slide-out {
  to {
    opacity: 0;
    transform: scale(0.94);
  }
}
</style>
