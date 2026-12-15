<script setup lang="ts">
import { Field } from "@ark-ui/vue/field";
import { Tooltip } from "@ark-ui/vue/tooltip";
import { Crosshair } from "@lucide/vue";
import { computed } from "vue";
import { useCursorCapture } from "../composables/useCursorCapture";
import {
  CLICK_COUNT_LABELS,
  CLICK_COUNT_MAX,
  COORD_LIMIT,
  CURSOR_CAPTURE_SECONDS,
  MAX_WAIT_MS,
  MOUSE_BUTTON_LABELS,
  TEXT_MAX_CHARS,
  WHEEL_MAX_NOTCHES,
  WHEEL_NOTCH,
} from "../constants";
import {
  MouseButton,
  StepType,
  type KeyStroke,
  type MacroStep,
} from "../types/macro";
import KeyComboInput from "./KeyComboInput.vue";
import { KEY_CATALOG, keyByCode, strokeLabel } from "./keyNames";
import KeyPicker from "./KeyPicker.vue";
import NumberField from "./NumberField.vue";
import OptionSelect from "./OptionSelect.vue";

const step = defineModel<MacroStep>({ required: true });

type PositionedStep = Extract<MacroStep, { x: number; y: number }>;
type ButtonStep = Extract<MacroStep, { button: MouseButton }>;
type SingleKeyStep = Extract<MacroStep, { key: KeyStroke }>;

enum WheelDirection {
  Up = "up",
  Down = "down",
  Left = "left",
  Right = "right",
}

const WHEEL_DIRECTION_LABELS: Record<WheelDirection, string> = {
  [WheelDirection.Up]: "Arriba",
  [WheelDirection.Down]: "Abajo",
  [WheelDirection.Left]: "Izquierda",
  [WheelDirection.Right]: "Derecha",
};
const CAPTURE_ICON_SIZE = 14;
const WAIT_STEP_MS = 100;
const TOOLTIP_OPEN_DELAY_MS = 400;
const WHEEL_OPTIONS = Object.values(WheelDirection).map((value) => ({
  value,
  label: WHEEL_DIRECTION_LABELS[value],
}));
const MOUSE_BUTTON_OPTIONS = Object.values(MouseButton).map((value) => ({
  value,
  label: MOUSE_BUTTON_LABELS[value],
}));
const CLICK_COUNT_OPTIONS = Array.from({ length: CLICK_COUNT_MAX }, (_, i) => ({
  value: String(i + 1),
  label: CLICK_COUNT_LABELS[i + 1],
}));

const { capturing, capture } = useCursorCapture();

function hasPosition(s: MacroStep): s is PositionedStep {
  return "x" in s;
}

function hasButton(s: MacroStep): s is ButtonStep {
  return "button" in s;
}

function isSingleKey(s: MacroStep): s is SingleKeyStep {
  return s.type === StepType.KeyDown || s.type === StepType.KeyUp;
}

/*
|-------------------------------------------------------------------------------
| Setters tipados por campo
|-------------------------------------------------------------------------------
*/

function setCoord(axis: "x" | "y", value: number): void {
  const s = step.value;
  if (hasPosition(s)) {
    step.value = { ...s, [axis]: value };
  }
}

async function capturePosition(): Promise<void> {
  const position = await capture();
  const s = step.value;
  if (position && hasPosition(s)) {
    step.value = { ...s, x: position.x, y: position.y };
  }
}

function setButton(button: MouseButton): void {
  const s = step.value;
  if (hasButton(s)) {
    step.value = { ...s, button };
  }
}

function setWait(ms: number): void {
  if (step.value.type === StepType.Wait) {
    step.value = { ...step.value, ms };
  }
}

function setText(text: string): void {
  if (step.value.type === StepType.Text) {
    step.value = { ...step.value, text: text.slice(0, TEXT_MAX_CHARS) };
  }
}

function setClickCount(raw: string): void {
  const count = CLICK_COUNT_OPTIONS.findIndex((o) => o.value === raw) + 1;
  if (step.value.type === StepType.Click && count > 0) {
    step.value = { ...step.value, count };
  }
}

const comboKeys = computed<KeyStroke[]>({
  get: () => (step.value.type === StepType.KeyCombo ? step.value.keys : []),
  set: (keys) => {
    if (step.value.type === StepType.KeyCombo) {
      step.value = { ...step.value, keys };
    }
  },
});

/** Código del catálogo que coincide con la tecla actual; null si se grabó una tecla fuera del catálogo. */
const singleKeyCode = computed(() => {
  const s = step.value;
  if (!isSingleKey(s)) {
    return null;
  }
  return (
    KEY_CATALOG.find(
      (k) =>
        k.stroke.scan === s.key.scan && k.stroke.extended === s.key.extended,
    )?.code ?? null
  );
});

function setSingleKey(code: string | null): void {
  const s = step.value;
  const stroke = code === null ? undefined : keyByCode(code)?.stroke;
  if (isSingleKey(s) && stroke) {
    step.value = { ...s, key: stroke };
  }
}

const wheelDirection = computed(() => {
  const s = step.value;
  if (s.type !== StepType.Wheel) {
    return WheelDirection.Down;
  }
  if (s.horizontal) {
    return s.delta > 0 ? WheelDirection.Right : WheelDirection.Left;
  }
  return s.delta > 0 ? WheelDirection.Up : WheelDirection.Down;
});

const wheelNotches = computed(() =>
  step.value.type === StepType.Wheel
    ? Math.max(1, Math.round(Math.abs(step.value.delta) / WHEEL_NOTCH))
    : 1,
);

function setWheel(direction: WheelDirection, notches: number): void {
  if (step.value.type !== StepType.Wheel) {
    return;
  }
  const positive =
    direction === WheelDirection.Up || direction === WheelDirection.Right;
  const horizontal =
    direction === WheelDirection.Left || direction === WheelDirection.Right;
  step.value = {
    ...step.value,
    horizontal,
    delta: (positive ? 1 : -1) * notches * WHEEL_NOTCH,
  };
}
</script>

<template>
  <div class="fields">
    <template v-if="step.type === StepType.Wait">
      <NumberField
        class="num"
        label="Milisegundos de espera"
        :model-value="step.ms"
        :min="0"
        :max="MAX_WAIT_MS"
        :step="WAIT_STEP_MS"
        integer
        @update:model-value="setWait"
      />
      <span class="unit">ms</span>
    </template>

    <Field.Root
      v-else-if="step.type === StepType.Text"
      class="text-field"
      :invalid="step.text.length === 0"
    >
      <Field.Label class="visually-hidden">Texto a escribir</Field.Label>
      <Field.Textarea
        class="text"
        rows="1"
        :maxlength="TEXT_MAX_CHARS"
        :model-value="step.text"
        placeholder="Texto a escribir (Intro = salto de línea)"
        @update:model-value="setText"
      />
    </Field.Root>

    <KeyComboInput
      v-else-if="step.type === StepType.KeyCombo"
      v-model="comboKeys"
    />

    <KeyPicker
      v-else-if="step.type === StepType.KeyDown || step.type === StepType.KeyUp"
      label="Tecla"
      :model-value="singleKeyCode"
      :placeholder="strokeLabel(step.key)"
      @update:model-value="setSingleKey"
    />

    <template v-if="step.type === StepType.Wheel">
      <OptionSelect
        label="Dirección de la rueda"
        :options="WHEEL_OPTIONS"
        :model-value="wheelDirection"
        @update:model-value="setWheel($event, wheelNotches)"
      />
      <NumberField
        class="num num--small"
        label="Muescas de rueda"
        :model-value="wheelNotches"
        :min="1"
        :max="WHEEL_MAX_NOTCHES"
        integer
        @update:model-value="setWheel(wheelDirection, $event)"
      />
      <span class="unit">muescas</span>
    </template>

    <OptionSelect
      v-if="step.type === StepType.Click"
      label="Tipo de clic"
      :options="CLICK_COUNT_OPTIONS"
      :model-value="String(step.count)"
      @update:model-value="setClickCount"
    />

    <OptionSelect
      v-if="hasButton(step)"
      label="Botón del mouse"
      :options="MOUSE_BUTTON_OPTIONS"
      :model-value="step.button"
      @update:model-value="setButton"
    />

    <template v-if="hasPosition(step)">
      <span class="unit">en</span>
      <NumberField
        class="num"
        label="Coordenada X"
        :model-value="step.x"
        :min="-COORD_LIMIT"
        :max="COORD_LIMIT"
        integer
        @update:model-value="setCoord('x', $event)"
      />
      <NumberField
        class="num"
        label="Coordenada Y"
        :model-value="step.y"
        :min="-COORD_LIMIT"
        :max="COORD_LIMIT"
        integer
        @update:model-value="setCoord('y', $event)"
      />
      <Tooltip.Root
        :open-delay="TOOLTIP_OPEN_DELAY_MS"
        lazy-mount
        unmount-on-exit
      >
        <Tooltip.Trigger
          type="button"
          class="capture"
          :disabled="capturing"
          @click="capturePosition"
        >
          <Crosshair :size="CAPTURE_ICON_SIZE" :stroke-width="2" />
          {{ capturing ? "Capturando…" : "Capturar" }}
        </Tooltip.Trigger>
        <Teleport to="body">
          <Tooltip.Positioner>
            <Tooltip.Content class="tip">
              La ventana se oculta {{ CURSOR_CAPTURE_SECONDS }} s: coloca el
              cursor sobre el objetivo
            </Tooltip.Content>
          </Tooltip.Positioner>
        </Teleport>
      </Tooltip.Root>
    </template>
  </div>
</template>

<style scoped>
.fields {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  min-width: 0;
}

.text,
.capture {
  padding: 4px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
}

.num {
  width: 90px;
}

.num--small {
  width: 64px;
}

.text-field {
  display: flex;
  flex: 1;
  min-width: 220px;
}

.text {
  flex: 1;
  min-height: 30px;
  box-sizing: border-box;
  resize: vertical;
}

.text:focus {
  border-color: var(--accent);
  outline: none;
}

.text[data-invalid] {
  border-color: var(--danger);
}

.unit {
  color: var(--text-muted);
}

.capture {
  display: inline-flex;
  gap: 4px;
  align-items: center;
  cursor: pointer;
}

.tip {
  max-width: 260px;
  padding: 6px 8px;
  border-radius: 6px;
  background: var(--text);
  color: var(--background);
  font-size: 0.78rem;
}
</style>
