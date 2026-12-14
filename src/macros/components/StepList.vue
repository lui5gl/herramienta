<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Tooltip, useTooltip } from "@ark-ui/vue/tooltip";
import {
  ArrowDown,
  ArrowUp,
  Copy,
  Keyboard,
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
          Pasos <span class="count">{{ steps.length }}</span>
        </h3>
        <ark.button
          v-if="mouseMoveCount > 0"
          type="button"
          class="ghost-button"
          @click="removeMouseMoves"
        >
          Quitar {{ mouseMoveCount }} movimientos del ratón
        </ark.button>
      </header>

      <div class="toolbar" role="toolbar" aria-label="Añadir paso">
        <span class="toolbar-label">
          {{
            selectedIndex === null
              ? "Añadir al final:"
              : `Añadir tras el paso ${selectedIndex + 1}:`
          }}
        </span>
        <ark.button
          v-for="type in ADDABLE_STEPS"
          :key="type"
          type="button"
          class="add-button"
          @click="addStep(type)"
        >
          <component
            :is="STEP_ICONS[type]"
            :size="ICON_SIZE"
            :stroke-width="ICON_STROKE"
          />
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
          <span class="step-index">{{ index + 1 }}</span>
          <component
            :is="STEP_ICONS[step.type]"
            class="step-icon"
            :size="ICON_SIZE"
            :stroke-width="ICON_STROKE"
          />
          <span class="step-type">{{ STEP_TYPE_LABELS[step.type] }}</span>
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
.steps-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}

h3 {
  margin: 0;
  font-size: 0.95rem;
}

.count {
  margin-left: 4px;
  color: var(--text-muted);
  font-weight: 500;
}

.empty {
  color: var(--text-muted);
}

.step-list {
  margin: 0;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: 10px;
  list-style: none;
  overflow: hidden;
}

.toolbar {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  margin-bottom: 10px;
}

.toolbar-label {
  color: var(--text-muted);
  font-size: 0.8rem;
}

.add-button {
  display: inline-flex;
  gap: 5px;
  align-items: center;
  padding: 5px 10px;
  border: 1px dashed var(--border);
  border-radius: 8px;
  background: var(--surface);
  color: inherit;
  font: inherit;
  font-size: 0.82rem;
  cursor: pointer;
}

.add-button:hover {
  border-color: var(--accent);
  border-style: solid;
}

.capture-error {
  color: var(--danger);
  font-size: 0.8rem;
}

.step {
  display: grid;
  grid-template-columns: 44px 20px 110px 1fr auto;
  gap: 8px;
  align-items: center;
  min-height: 38px;
  padding: 4px 8px;
  border-bottom: 1px solid var(--border);
  font-size: 0.85rem;
}

.step:last-child {
  border-bottom: none;
}

.step:hover {
  background: var(--hover);
}

.step--selected {
  background: color-mix(in srgb, var(--accent) 10%, transparent);
  box-shadow: inset 3px 0 0 var(--accent);
}

.step--invalid .step-index {
  color: var(--danger);
}

.step-index {
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.75rem;
  text-align: right;
}

.step-icon {
  color: var(--text-muted);
}

.step--wait .step-icon {
  color: #ff8c00;
}

.step--keyDown .step-icon,
.step--keyUp .step-icon {
  color: var(--accent);
}

.step--keyCombo .step-icon,
.step--text .step-icon {
  color: var(--accent);
}

.step--mouseDown .step-icon,
.step--mouseUp .step-icon,
.step--click .step-icon,
.step--wheel .step-icon {
  color: #16a34a;
}

.step-type {
  font-weight: 500;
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

.step-actions {
  display: flex;
  opacity: 0;
}

.step:hover .step-actions,
.step--selected .step-actions,
.step-actions:focus-within {
  opacity: 1;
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
