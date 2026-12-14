<script setup lang="ts">
import { NumberInput } from "@ark-ui/vue/number-input";
import { ChevronDown, ChevronUp } from "@lucide/vue";
import { computed, ref, watch } from "vue";

const props = withDefaults(
  defineProps<{
    label: string;
    min: number;
    max: number;
    step?: number;
    integer?: boolean;
    disabled?: boolean;
    invalid?: boolean;
    /** Muestra el campo vacío sin alterar el valor (p. ej. repeticiones sin fin). */
    blank?: boolean;
  }>(),
  { step: 1, integer: false, disabled: false, invalid: false, blank: false },
);

const model = defineModel<number>({ required: true });

const STEPPER_ICON_SIZE = 12;
const MAX_FRACTION_DIGITS = 3;

const formatOptions = computed<Intl.NumberFormatOptions>(() => ({
  useGrouping: false,
  maximumFractionDigits: props.integer ? 0 : MAX_FRACTION_DIGITS,
}));

const text = ref(toText());

function toText(): string {
  return props.blank ? "" : String(model.value);
}

// Solo se reescribe el texto si cambia el valor externo: así no se pisa lo que se está tecleando.
watch([model, () => props.blank], () => {
  if (props.blank || Number.parseFloat(text.value) !== model.value) {
    text.value = toText();
  }
});

// Los valores fuera de rango o incompletos se ignoran al teclear; Ark los ajusta al perder el foco.
function onValueChange(details: NumberInput.ValueChangeDetails): void {
  text.value = details.value;
  const value = details.valueAsNumber;
  const inRange =
    Number.isFinite(value) && value >= props.min && value <= props.max;
  if (inRange && (!props.integer || Number.isInteger(value))) {
    model.value = value;
  }
}
</script>

<template>
  <NumberInput.Root
    class="number"
    :model-value="text"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    :invalid="invalid"
    :format-options="formatOptions"
    :input-mode="integer ? 'numeric' : 'decimal'"
    @value-change="onValueChange"
  >
    <NumberInput.Label class="visually-hidden">{{ label }}</NumberInput.Label>
    <NumberInput.Control class="number-control">
      <NumberInput.Input class="number-input" />
      <span class="number-steppers">
        <NumberInput.IncrementTrigger class="number-stepper">
          <ChevronUp :size="STEPPER_ICON_SIZE" :stroke-width="2" />
        </NumberInput.IncrementTrigger>
        <NumberInput.DecrementTrigger class="number-stepper">
          <ChevronDown :size="STEPPER_ICON_SIZE" :stroke-width="2" />
        </NumberInput.DecrementTrigger>
      </span>
    </NumberInput.Control>
  </NumberInput.Root>
</template>

<style scoped>
.number {
  width: 90px;
}

.number-control {
  position: relative;
  display: flex;
}

.number-input {
  box-sizing: border-box;
  width: 100%;
  padding: 4px 22px 4px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
  font-variant-numeric: tabular-nums;
}

.number-input[data-invalid] {
  border-color: var(--danger);
}

.number-input[data-disabled] {
  cursor: not-allowed;
  opacity: 0.5;
}

.number-steppers {
  position: absolute;
  top: 1px;
  right: 1px;
  bottom: 1px;
  display: flex;
  flex-direction: column;
  width: 18px;
  border-left: 1px solid var(--border);
}

.number-stepper {
  display: grid;
  flex: 1;
  place-items: center;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.number-stepper:hover:not([data-disabled]) {
  background: var(--hover);
}

.number-stepper[data-disabled] {
  cursor: not-allowed;
  opacity: 0.4;
}
</style>
