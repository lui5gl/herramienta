<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Tooltip, useTooltip } from "@ark-ui/vue/tooltip";
import {
  ArrowDown,
  ArrowUp,
  Copy,
  Keyboard,
  ListOrdered,
  Mouse,
  MousePointer2,
  MousePointerClick,
  Timer,
  Trash2,
  Type,
} from "@lucide/vue";
import { computed, ref, type Component } from "vue";
import { useCursorCapture } from "../composables/useCursorCapture";
import {
  DEFAULT_WAIT_MS,
  ICON_SIZE,
  ICON_STROKE,
  MAX_WAIT_MS,
  STEP_PAGE_SIZE,
  STEP_TYPE_LABELS,
  WHEEL_NOTCH,
} from "../constants";
import { stepIssue } from "../format";
import { MouseButton, StepType, type MacroStep } from "../types/macro";
import StepFields from "./StepFields.vue";

const steps = defineModel<MacroStep[]>({ required: true });

const STEP_ICONS: Record<StepType, Component> = {
  [StepType.Wait]: Timer,
  [StepType.KeyDown]: Keyboard,
  [StepType.KeyUp]: Keyboard,
  [StepType.MouseMove]: MousePointer2,
  [StepType.MouseDown]: MousePointerClick,
  [StepType.MouseUp]: MousePointerClick,
  [StepType.Wheel]: Mouse,
  [StepType.Text]: Type,
  [StepType.KeyCombo]: Keyboard,
  [StepType.Click]: MousePointerClick,
};

/** Pasos que se pueden añadir a mano, en el orden de la barra. */
const ADDABLE_STEPS = [
  StepType.Click,
  StepType.Text,
  StepType.KeyCombo,
  StepType.Wait,
  StepType.MouseMove,
  StepType.Wheel,
] as const;
type AddableStep = (typeof ADDABLE_STEPS)[number];

function createStep(type: AddableStep): MacroStep {
  switch (type) {
    case StepType.Click:
      return { type, button: MouseButton.Left, x: 0, y: 0, count: 1 };
    case StepType.Text:
      return { type, text: "" };
    case StepType.KeyCombo:
      return { type, keys: [] };
    case StepType.Wait:
      return { type, ms: DEFAULT_WAIT_MS };
    case StepType.MouseMove:
      return { type, x: 0, y: 0 };
    case StepType.Wheel:
      return { type, delta: -WHEEL_NOTCH, horizontal: false, x: 0, y: 0 };
  }
}

enum StepAction {
  MoveUp = "move-up",
  MoveDown = "move-down",
  Duplicate = "duplicate",
  Remove = "remove",
}

const STEP_ACTION_LABELS: Record<StepAction, string> = {
  [StepAction.MoveUp]: "Subir",
  [StepAction.MoveDown]: "Bajar",
  [StepAction.Duplicate]: "Duplicar",
  [StepAction.Remove]: "Eliminar",
};
const TOOLTIP_OPEN_DELAY_MS = 400;

const { error: captureError } = useCursorCapture();
const selectedIndex = ref<number | null>(null);
const visibleCount = ref(STEP_PAGE_SIZE);
const visibleSteps = computed(() => steps.value.slice(0, visibleCount.value));
const visibleLength = computed(() => visibleSteps.value.length);

// Un único tooltip para todos los botones de las filas: evita instanciar uno por botón.
const tooltip = useTooltip({
  openDelay: TOOLTIP_OPEN_DELAY_MS,
  positioning: { placement: "top" },
});
const tipValue = (action: StepAction, index: number): string =>
  `${action}-${index}`;
const tipLabels = computed(
  () =>
    new Map(
      Array.from({ length: visibleLength.value }, (_, index) =>
        Object.values(StepAction).map((action): [string, string] => [
          tipValue(action, index),
          STEP_ACTION_LABELS[action],
        ]),
      ).flat(),
    ),
);
const activeTip = computed(
  () => tipLabels.value.get(tooltip.value.triggerValue ?? "") ?? "",
);
const hiddenCount = computed(() =>
  Math.max(0, steps.value.length - visibleCount.value),
);
const mouseMoveCount = computed(
  () => steps.value.filter((s) => s.type === StepType.MouseMove).length,
);

function replaceSteps(next: MacroStep[], select: number | null): void {
  steps.value = next;
  selectedIndex.value = select;
  if (select !== null && select >= visibleCount.value) {
    visibleCount.value = select + 1;
  }
}

// Se inserta tras el paso seleccionado para poder construir la macro en cualquier punto.
function addStep(type: AddableStep): void {
  const at =
    selectedIndex.value === null ? steps.value.length : selectedIndex.value + 1;
  replaceSteps(
    [...steps.value.slice(0, at), createStep(type), ...steps.value.slice(at)],
    at,
  );
}

function updateStep(index: number, step: MacroStep): void {
  steps.value = steps.value.map((s, i) => (i === index ? step : s));
}

function moveStep(index: number, offset: -1 | 1): void {
  const target = index + offset;
  if (target < 0 || target >= steps.value.length) {
    return;
  }
  const next = [...steps.value];
  [next[index], next[target]] = [next[target], next[index]];
  replaceSteps(next, target);
}

function duplicateStep(index: number): void {
  const copy = structuredClone(steps.value[index]);
  replaceSteps(
    [...steps.value.slice(0, index + 1), copy, ...steps.value.slice(index + 1)],
    index + 1,
  );
}

function removeStep(index: number): void {
  const next = steps.value.filter((_, i) => i !== index);
  replaceSteps(
    next,
    next.length === 0 ? null : Math.min(index, next.length - 1),
  );
}

// Al quitar los movimientos, las esperas que quedan contiguas se funden para conservar el ritmo.
function removeMouseMoves(): void {
  const result: MacroStep[] = [];
  for (const step of steps.value) {
    if (step.type === StepType.MouseMove) {
      continue;
    }
    const last = result[result.length - 1];
    if (step.type === StepType.Wait && last?.type === StepType.Wait) {
      result[result.length - 1] = {
        type: StepType.Wait,
        ms: Math.min(last.ms + step.ms, MAX_WAIT_MS),
      };
      continue;
    }
    result.push(step);
  }
  steps.value = result;
}
</script>

<template>
  <Tooltip.RootProvider :value="tooltip">
    <section class="steps">
      <header class="steps-header">
        <h3>
          <ListOrdered :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Pasos <span class="count">{{ steps.length }}</span>
        </h3>
        <ark.button
          v-if="mouseMoveCount > 0"
          type="button"
          class="secondary-button prune-button"
          @click="removeMouseMoves"
        >
          <MousePointer2 :size="14" :stroke-width="ICON_STROKE" />
          Quitar {{ mouseMoveCount }}
          {{ mouseMoveCount === 1 ? "movimiento" : "movimientos" }} del mouse
        </ark.button>
      </header>

      <div class="toolbar" role="toolbar" aria-label="Añadir paso">
        <span class="toolbar-label">
          {{
            selectedIndex === null
              ? "Añadir al final"
              : `Añadir tras el paso ${selectedIndex + 1}`
          }}
        </span>
        <ark.button
          v-for="type in ADDABLE_STEPS"
          :key="type"
          type="button"
          class="add-button"
          :class="`step--${type}`"
          @click="addStep(type)"
        >
          <span class="add-icon">
            <component
              :is="STEP_ICONS[type]"
              :size="13"
              :stroke-width="ICON_STROKE"
            />
          </span>
          {{ STEP_TYPE_LABELS[type] }}
        </ark.button>
      </div>

      <p v-if="captureError" class="capture-error" role="alert">
        {{ captureError }}
      </p>

      <p v-if="steps.length === 0" class="empty">
        La macro no tiene pasos: añádelos con la barra de arriba o grábala.
      </p>

      <ol v-else class="step-list">
        <li
          v-for="(step, index) in visibleSteps"
          :key="index"
          class="step"
          :class="[
            `step--${step.type}`,
            {
              'step--selected': index === selectedIndex,
              'step--invalid': stepIssue(step),
            },
          ]"
          @click="selectedIndex = index"
          @focusin="selectedIndex = index"
        >
          <span class="step-node">
            <component
              :is="STEP_ICONS[step.type]"
              :size="15"
              :stroke-width="ICON_STROKE"
            />
          </span>
          <div class="step-card">
          <span class="step-head">
            <span class="step-index">Paso {{ index + 1 }}</span>
            <span class="step-type">{{ STEP_TYPE_LABELS[step.type] }}</span>
          </span>
          <div class="step-fields">
            <StepFields
              :model-value="step"
              @update:model-value="updateStep(index, $event)"
            />
            <small v-if="stepIssue(step)" class="step-issue">{{
              stepIssue(step)
            }}</small>
          </div>
          <span class="step-actions">
            <Tooltip.Trigger
              :value="tipValue(StepAction.MoveUp, index)"
              type="button"
              class="icon-button"
              :disabled="index === 0"
              :aria-label="`Subir paso ${index + 1}`"
              @click.stop="moveStep(index, -1)"
            >
              <ArrowUp :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            </Tooltip.Trigger>
            <Tooltip.Trigger
              :value="tipValue(StepAction.MoveDown, index)"
              type="button"
              class="icon-button"
              :disabled="index === steps.length - 1"
              :aria-label="`Bajar paso ${index + 1}`"
              @click.stop="moveStep(index, 1)"
            >
              <ArrowDown :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            </Tooltip.Trigger>
            <Tooltip.Trigger
              :value="tipValue(StepAction.Duplicate, index)"
              type="button"
              class="icon-button"
              :aria-label="`Duplicar paso ${index + 1}`"
              @click.stop="duplicateStep(index)"
            >
              <Copy :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            </Tooltip.Trigger>
            <Tooltip.Trigger
              :value="tipValue(StepAction.Remove, index)"
              type="button"
              class="icon-button"
              :aria-label="`Eliminar paso ${index + 1}`"
              @click.stop="removeStep(index)"
            >
              <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            </Tooltip.Trigger>
          </span>
          </div>
        </li>
      </ol>

      <ark.button
        v-if="hiddenCount > 0"
        type="button"
        class="ghost-button more"
        @click="visibleCount += STEP_PAGE_SIZE"
      >
        Mostrar más ({{ hiddenCount }} restantes)
      </ark.button>
    </section>

    <Teleport to="body">
      <Tooltip.Positioner>
        <Tooltip.Content class="tip">{{ activeTip }}</Tooltip.Content>
      </Tooltip.Positioner>
    </Teleport>
  </Tooltip.RootProvider>
</template>

<style scoped>
.steps {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 18px;
  border: 1px solid var(--border);
  border-radius: 16px;
  background: var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

h3 :deep(svg) {
  color: var(--accent);
}

.steps-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 30px;
}

h3 {
  display: flex;
  gap: 8px;
  align-items: center;
  margin: 0;
  font-size: 0.92rem;
  font-weight: 600;
}

.count {
  padding: 0 7px;
  border-radius: 999px;
  background: var(--hover);
  color: var(--text-muted);
  font-size: 0.75rem;
  font-weight: 500;
  line-height: 1.6;
}

.empty {
  margin: 0;
  padding: 20px;
  border: 1px dashed var(--border);
  border-radius: 10px;
  color: var(--text-muted);
  font-size: 0.85rem;
  text-align: center;
}

/* ---------- Paleta para añadir pasos ---------- */

.toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  padding: 8px;
  border-radius: 12px;
  background: var(--hover);
}

.toolbar-label {
  flex-basis: 100%;
  margin: 0 2px 2px;
  color: var(--text-muted);
  font-size: 0.7rem;
  font-weight: 650;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.add-button {
  display: inline-flex;
  gap: 7px;
  align-items: center;
  height: 30px;
  padding: 0 10px 0 4px;
  border: 1px solid var(--border);
  border-radius: 9px;
  background: var(--surface);
  color: inherit;
  font: inherit;
  font-size: 0.8rem;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
  transition:
    border-color 0.12s ease,
    transform 0.12s ease,
    box-shadow 0.12s ease;
}

.add-icon {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 6px;
  background: color-mix(in srgb, var(--step-color) 16%, transparent);
  color: var(--step-color);
}

.add-button:hover {
  border-color: color-mix(in srgb, var(--step-color) 55%, transparent);
  box-shadow: 0 4px 12px color-mix(in srgb, var(--step-color) 18%, transparent);
  transform: translateY(-1px);
}

.capture-error {
  margin: 0;
  color: var(--danger);
  font-size: 0.8rem;
}

/* ---------- Línea de tiempo ---------- */

.prune-button {
  min-height: 30px;
  font-size: 0.8rem;
}

.step-list {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.step {
  --step-color: var(--text-muted);
  position: relative;
  display: grid;
  grid-template-columns: 34px minmax(0, 1fr);
  gap: 12px;
  align-items: center;
  font-size: 0.85rem;
}

/* Conector vertical entre nodos */
.step::before {
  position: absolute;
  top: -14px;
  bottom: -14px;
  left: 16px;
  width: 2px;
  background: var(--border);
  content: "";
}

.step:first-child::before {
  top: 50%;
}

.step:last-child::before {
  bottom: 50%;
}

.step:only-child::before {
  display: none;
}

.step-node {
  position: relative;
  z-index: 1;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  box-sizing: border-box;
  border: 1px solid color-mix(in srgb, var(--step-color) 40%, transparent);
  border-radius: 50%;
  background: color-mix(in srgb, var(--step-color) 14%, var(--surface));
  color: var(--step-color);
  transition: transform 0.15s ease;
}

.step--selected .step-node {
  border-color: var(--step-color);
  background: var(--step-color);
  color: #fff;
  box-shadow: 0 0 0 4px color-mix(in srgb, var(--step-color) 20%, transparent);
  transform: scale(1.06);
}

.step-card {
  position: relative;
  display: grid;
  grid-template-columns: 120px minmax(0, 1fr);
  gap: 12px;
  align-items: center;
  min-height: 48px;
  padding: 8px 14px;
  box-sizing: border-box;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--field);
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease;
}

.step:hover .step-card {
  border-color: color-mix(in srgb, var(--step-color) 35%, var(--border));
}

.step--selected .step-card {
  border-color: color-mix(in srgb, var(--step-color) 60%, transparent);
  box-shadow: 0 6px 18px color-mix(in srgb, var(--step-color) 14%, transparent);
}

.step--invalid .step-card {
  border-color: color-mix(in srgb, var(--danger) 55%, transparent);
}

.step-head {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.step-index {
  color: var(--text-muted);
  font-size: 0.68rem;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.step--invalid .step-index {
  color: var(--danger);
}

.step--wait {
  --step-color: #f59e0b;
}

.step--keyDown,
.step--keyUp,
.step--keyCombo,
.step--text {
  --step-color: #4c8cff;
}

.step--mouseDown,
.step--mouseUp,
.step--click,
.step--wheel {
  --step-color: #16a34a;
}

.step--mouseMove {
  --step-color: #8b5cf6;
}

.step-type {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.step-fields {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  font-size: 0.8rem;
}

.step-issue {
  color: var(--danger);
}

/* Barra flotante sobre el borde superior: no roba ancho a los campos */
.step-actions {
  position: absolute;
  top: -16px;
  right: 10px;
  z-index: 2;
  display: flex;
  gap: 1px;
  padding: 1px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.12s ease;
}

.step-actions .icon-button {
  width: 24px;
  height: 24px;
  border-radius: 6px;
}

.step:hover .step-actions,
.step--selected .step-actions,
.step-actions:focus-within {
  opacity: 1;
  pointer-events: auto;
}

.more {
  margin-top: 8px;
}

.tip {
  padding: 4px 8px;
  border-radius: 6px;
  background: var(--text);
  color: var(--background);
  font-size: 0.78rem;
}
</style>
