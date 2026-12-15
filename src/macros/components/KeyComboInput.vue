<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Keyboard, X } from "@lucide/vue";
import { computed, ref } from "vue";
import { KEY_COMBO_MAX_KEYS } from "../constants";
import type { KeyStroke } from "../types/macro";
import KeyPicker from "./KeyPicker.vue";
import { KEY_CATALOG, KeyGroup, keyByCode, strokeLabel } from "./keyNames";

const keys = defineModel<KeyStroke[]>({ required: true });

const CHIP_ICON_SIZE = 12;
type ModifierFlag = "ctrlKey" | "altKey" | "shiftKey" | "metaKey";
const MODIFIER_CODES = new Set(
  KEY_CATALOG.filter((k) => k.group === KeyGroup.Modifiers).map((k) => k.code),
);
const MODIFIER_FLAGS: [ModifierFlag, string][] = [
  ["ctrlKey", "ControlLeft"],
  ["altKey", "AltLeft"],
  ["shiftKey", "ShiftLeft"],
  ["metaKey", "MetaLeft"],
];

const capturing = ref(false);
/** Modificador pulsado sin tecla principal: si se suelta solo, la combinación es él mismo. */
let loneModifier: string | null = null;

const full = computed(() => keys.value.length >= KEY_COMBO_MAX_KEYS);

function sameStroke(a: KeyStroke, b: KeyStroke): boolean {
  return a.vk === b.vk && a.scan === b.scan && a.extended === b.extended;
}

function finish(codes: string[]): void {
  const strokes = codes
    .map((c) => keyByCode(c)?.stroke)
    .filter((s): s is KeyStroke => s !== undefined);
  if (strokes.length > 0) {
    keys.value = strokes.slice(0, KEY_COMBO_MAX_KEYS);
  }
  capturing.value = false;
  loneModifier = null;
}

function onKeydown(event: KeyboardEvent): void {
  if (!capturing.value) {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
  if (MODIFIER_CODES.has(event.code)) {
    loneModifier = event.code;
    return;
  }
  const modifiers = MODIFIER_FLAGS.filter(([flag]) => event[flag]).map(
    ([, code]) => code,
  );
  finish([...modifiers, event.code]);
}

function onKeyup(event: KeyboardEvent): void {
  if (capturing.value && loneModifier === event.code) {
    event.preventDefault();
    finish([event.code]);
  }
}

function addKey(code: string | null): void {
  const stroke = code === null ? undefined : keyByCode(code)?.stroke;
  if (stroke && !full.value && !keys.value.some((k) => sameStroke(k, stroke))) {
    keys.value = [...keys.value, stroke];
  }
}

function removeAt(index: number): void {
  keys.value = keys.value.filter((_, i) => i !== index);
}
</script>

<template>
  <div class="combo">
    <span v-for="(stroke, index) in keys" :key="index" class="combo-key">
      <kbd>{{ strokeLabel(stroke) }}</kbd>
      <ark.button
        type="button"
        class="chip-remove"
        :aria-label="`Quitar ${strokeLabel(stroke)}`"
        @click="removeAt(index)"
      >
        <X :size="CHIP_ICON_SIZE" :stroke-width="2" />
      </ark.button>
    </span>
    <span v-if="keys.length === 0" class="combo-empty">Sin teclas</span>

    <ark.button
      type="button"
      class="capture"
      :class="{ 'capture--active': capturing }"
      :aria-pressed="capturing"
      @click="capturing = true"
      @keydown="onKeydown"
      @keyup="onKeyup"
      @blur="capturing = false"
    >
      <Keyboard :size="CHIP_ICON_SIZE" :stroke-width="2" />
      {{ capturing ? "Presiona la combinación…" : "Capturar" }}
    </ark.button>

    <!-- Para teclas que Windows no entrega a la ventana (Win, Impr Pant, Alt+F4…) -->
    <KeyPicker
      label="Añadir tecla de la lista"
      placeholder="+ Tecla…"
      :model-value="null"
      :disabled="full"
      clear-on-select
      @update:model-value="addKey"
    />
  </div>
</template>

<style scoped>
.combo {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
}

.combo-key {
  display: inline-flex;
  align-items: center;
}

.combo-key + .combo-key::before {
  margin-right: 6px;
  color: var(--text-muted);
  content: "+";
}

.chip-remove {
  display: grid;
  place-items: center;
  width: 18px;
  height: 18px;
  padding: 0;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
}

.chip-remove:hover {
  background: var(--hover);
}

.combo-empty {
  color: #e81123;
  font-family: inherit;
}

.capture {
  display: inline-flex;
  gap: 4px;
  align-items: center;
  padding: 3px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
  cursor: pointer;
}

.capture--active {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
}
</style>
