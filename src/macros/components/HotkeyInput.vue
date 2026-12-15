<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { X } from "@lucide/vue";
import { ref } from "vue";
import { ICON_SIZE, ICON_STROKE } from "../constants";
import { hotkeyKeys } from "../format";
import type { Hotkey } from "../types/macro";

const model = defineModel<Hotkey | null>({ required: true });

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "ShiftLeft",
  "ShiftRight",
  "AltLeft",
  "AltRight",
  "MetaLeft",
  "MetaRight",
]);
const CLEAR_CODES = new Set(["Backspace", "Delete"]);

const capturing = ref(false);

function onKeydown(event: KeyboardEvent): void {
  if (!capturing.value) {
    return;
  }
  event.preventDefault();
  event.stopPropagation();
  // Se espera a la tecla principal: los modificadores solos no forman atajo.
  if (MODIFIER_CODES.has(event.code)) {
    return;
  }
  const plain =
    !event.ctrlKey && !event.altKey && !event.shiftKey && !event.metaKey;
  if (plain && event.code === "Escape") {
    capturing.value = false;
    return;
  }
  if (plain && CLEAR_CODES.has(event.code)) {
    model.value = null;
  } else {
    model.value = {
      ctrl: event.ctrlKey,
      alt: event.altKey,
      shift: event.shiftKey,
      meta: event.metaKey,
      code: event.code,
    };
  }
  capturing.value = false;
}
</script>

<template>
  <div class="hotkey">
    <ark.button
      type="button"
      class="hotkey-field"
      :class="{ 'hotkey-field--capturing': capturing }"
      :aria-pressed="capturing"
      @click="capturing = true"
      @keydown="onKeydown"
      @blur="capturing = false"
    >
      <span v-if="capturing" class="hotkey-hint"
        >Presiona la combinación… (Esc cancela)</span
      >
      <span v-else-if="model" class="hotkey-keys">
        <kbd v-for="key in hotkeyKeys(model)" :key="key">{{ key }}</kbd>
      </span>
      <span v-else class="hotkey-hint">Sin atajo: haz clic para asignar</span>
    </ark.button>
    <ark.button
      v-if="model"
      type="button"
      class="icon-button"
      aria-label="Quitar atajo"
      @click="model = null"
    >
      <X :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
    </ark.button>
  </div>
</template>

<style scoped>
.hotkey {
  display: flex;
  gap: 6px;
  align-items: center;
}

.hotkey-field {
  flex: 1;
  min-height: 34px;
  padding: 4px 10px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--field);
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.hotkey-field--capturing {
  border-color: var(--accent);
  box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent) 25%, transparent);
}

.hotkey-keys {
  display: inline-flex;
  gap: 4px;
}

.hotkey-hint {
  color: var(--text-muted);
}
</style>
