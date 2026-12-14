<script setup lang="ts">
import { Combobox, createListCollection } from "@ark-ui/vue/combobox";
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import { SegmentGroup } from "@ark-ui/vue/segment-group";
import { Switch } from "@ark-ui/vue/switch";
import { ChevronDown, Play, Save, Square, Trash2, Undo2 } from "@lucide/vue";
import { computed, ref, toRaw, watch } from "vue";
import { listRunningApps } from "../api/macrosBridge";
import {
  ICON_SIZE,
  ICON_STROKE,
  MACRO_NAME_MAX_CHARS,
  REPEAT_MAX,
  SPEED_MAX,
  SPEED_MIN,
  SPEED_PRESETS,
  START_DELAY_MAX_MS,
} from "../constants";
import { formatDuration, macroDurationMs, stepIssue } from "../format";
import type { Macro } from "../types/macro";
import CheckboxField from "./CheckboxField.vue";
import HotkeyInput from "./HotkeyInput.vue";
import NumberField from "./NumberField.vue";
import StepList from "./StepList.vue";

const props = defineProps<{
  macro: Macro;
  /** Esta macro se está reproduciendo. */
  playing: boolean;
  /** Hay alguna grabación o reproducción en curso. */
  busy: boolean;
}>();

const emit = defineEmits<{
  save: [item: Macro];
  play: [id: number];
  stop: [];
  remove: [id: number];
}>();

const MS_PER_SECOND = 1000;
const DELAY_STEP_SECONDS = 0.5;
const SPEED_STEP = 0.05;
const CHEVRON_SIZE = 14;

const draft = ref<Macro>(structuredClone(toRaw(props.macro)));
const deleteDialogOpen = ref(false);
const runningApps = ref<string[]>([]);
/** Texto tecleado en el ejecutable: solo esto acota las sugerencias, no la opción elegida. */
const appQuery = ref("");

// El padre sustituye la macro tras guardar: el borrador se reinicia con la versión persistida.
watch(
  () => props.macro,
  (macro) => {
    draft.value = structuredClone(toRaw(macro));
  },
);

const dirty = computed(
  () => JSON.stringify(draft.value) !== JSON.stringify(props.macro),
);
const nameValid = computed(() => {
  const length = draft.value.name.trim().length;
  return length > 0 && length <= MACRO_NAME_MAX_CHARS;
});
const exeValid = computed(
  () =>
    !draft.value.appTrigger ||
    /^[^\\/:]+\.exe$/i.test(draft.value.appTrigger.exeName.trim()),
);
const stepsValid = computed(() =>
  draft.value.steps.every((s) => stepIssue(s) === null),
);
const canSave = computed(
  () => dirty.value && nameValid.value && exeValid.value && stepsValid.value,
);
const duration = computed(() =>
  formatDuration(
    macroDurationMs(draft.value.steps) / draft.value.playback.speed,
  ),
);
const infinite = computed({
  get: () => draft.value.playback.repeatCount === 0,
  set: (enabled) => {
    draft.value.playback.repeatCount = enabled ? 0 : 1;
  },
});

const speedPreset = computed(
  () =>
    SPEED_PRESETS.find((p) => p === draft.value.playback.speed)?.toString() ??
    null,
);

function setSpeedPreset(details: { value: string | null }): void {
  const preset = SPEED_PRESETS.find((p) => p.toString() === details.value);
  if (preset !== undefined) {
    draft.value.playback.speed = preset;
  }
}

function setAppTriggerEnabled(enabled: boolean): void {
  draft.value.appTrigger = enabled ? { exeName: "", startDelayMs: 0 } : null;
  if (enabled) {
    void loadRunningApps();
  }
}

const startDelaySeconds = computed({
  get: () => (draft.value.appTrigger?.startDelayMs ?? 0) / MS_PER_SECOND,
  set: (seconds) => {
    if (draft.value.appTrigger) {
      draft.value.appTrigger.startDelayMs = Math.round(seconds * MS_PER_SECOND);
    }
  },
});

const appCollection = computed(() => {
  const query = appQuery.value.trim().toLowerCase();
  return createListCollection({
    items: runningApps.value.filter((app) => app.toLowerCase().includes(query)),
  });
});

function onExeInput(details: Combobox.InputValueChangeDetails): void {
  if (draft.value.appTrigger) {
    draft.value.appTrigger.exeName = details.inputValue;
  }
  if (details.reason === "input-change") {
    appQuery.value = details.inputValue;
  }
}

function onExeOpenChange(details: { open: boolean }): void {
  if (details.open) {
    appQuery.value = "";
    void loadRunningApps();
  }
}

// Sugerencias para el campo de ejecutable; si falla, el usuario puede escribirlo a mano.
async function loadRunningApps(): Promise<void> {
  try {
    runningApps.value = await listRunningApps();
  } catch {
    runningApps.value = [];
  }
}

function discard(): void {
  draft.value = structuredClone(toRaw(props.macro));
}

function confirmRemove(): void {
  deleteDialogOpen.value = false;
  emit("remove", props.macro.id);
}
</script>

<template>
  <form class="editor" @submit.prevent="canSave && emit('save', draft)">
    <Field.Root class="editor-header" :invalid="!nameValid">
      <Field.Label class="visually-hidden">Nombre de la macro</Field.Label>
      <Field.Input
        v-model="draft.name"
        class="name-input"
        :maxlength="MACRO_NAME_MAX_CHARS"
      />
      <span class="meta">{{ draft.steps.length }} pasos · {{ duration }}</span>
    </Field.Root>

    <div class="cards">
      <section class="card">
        <h3>Reproducción</h3>
        <div class="field">
          <span>Velocidad</span>
          <span class="inline">
            <NumberField
              v-model="draft.playback.speed"
              label="Velocidad"
              :min="SPEED_MIN"
              :max="SPEED_MAX"
              :step="SPEED_STEP"
            />
            <SegmentGroup.Root
              class="chips"
              :model-value="speedPreset"
              @value-change="setSpeedPreset"
            >
              <SegmentGroup.Label class="visually-hidden"
                >Velocidades predefinidas</SegmentGroup.Label
              >
              <SegmentGroup.Item
                v-for="preset in SPEED_PRESETS"
                :key="preset"
                :value="preset.toString()"
                class="chip"
              >
                <SegmentGroup.ItemText>{{ preset }}×</SegmentGroup.ItemText>
                <SegmentGroup.ItemControl />
                <SegmentGroup.ItemHiddenInput />
              </SegmentGroup.Item>
            </SegmentGroup.Root>
          </span>
        </div>
        <div class="field">
          <span>Repeticiones</span>
          <span class="inline">
            <NumberField
              v-model="draft.playback.repeatCount"
              label="Número de repeticiones"
              :min="1"
              :max="REPEAT_MAX"
              integer
              :disabled="infinite"
              :blank="infinite"
            />
            <CheckboxField v-model="infinite">Sin fin</CheckboxField>
          </span>
        </div>
      </section>

      <section class="card">
        <h3>Disparadores</h3>
        <div class="field">
          <span>Atajo de teclado</span>
          <HotkeyInput v-model="draft.hotkey" />
          <small>Inicia la macro; pulsarlo de nuevo la detiene.</small>
        </div>
        <div class="field">
          <Switch.Root
            class="switch"
            :checked="draft.appTrigger !== null"
            @update:checked="setAppTriggerEnabled"
          >
            <Switch.Control class="switch-control">
              <Switch.Thumb class="switch-thumb" />
            </Switch.Control>
            <Switch.Label>Iniciar al abrir una aplicación</Switch.Label>
            <Switch.HiddenInput />
          </Switch.Root>
          <span v-if="draft.appTrigger" class="inline">
            <Combobox.Root
              class="exe"
              :collection="appCollection"
              :input-value="draft.appTrigger.exeName"
              :invalid="!exeValid"
              allow-custom-value
              open-on-click
              @input-value-change="onExeInput"
              @open-change="onExeOpenChange"
            >
              <Combobox.Label class="visually-hidden"
                >Ejecutable que dispara la macro</Combobox.Label
              >
              <Combobox.Control class="exe-control">
                <Combobox.Input class="exe-input" placeholder="notepad.exe" />
                <Combobox.Trigger class="exe-trigger">
                  <ChevronDown :size="CHEVRON_SIZE" :stroke-width="2" />
                </Combobox.Trigger>
              </Combobox.Control>
              <Teleport to="body">
                <Combobox.Positioner>
                  <Combobox.Content class="popover">
                    <Combobox.Empty class="popover-empty"
                      >Ninguna aplicación abierta coincide</Combobox.Empty
                    >
                    <Combobox.Item
                      v-for="app in appCollection.items"
                      :key="app"
                      :item="app"
                      class="popover-item"
                    >
                      <Combobox.ItemText>{{ app }}</Combobox.ItemText>
                    </Combobox.Item>
                  </Combobox.Content>
                </Combobox.Positioner>
              </Teleport>
            </Combobox.Root>
            <NumberField
              v-model="startDelaySeconds"
              class="delay-input"
              label="Retardo inicial en segundos"
              :min="0"
              :max="START_DELAY_MAX_MS / MS_PER_SECOND"
              :step="DELAY_STEP_SECONDS"
            />
            <span class="unit">s de espera</span>
          </span>
        </div>
      </section>
    </div>

    <StepList v-model="draft.steps" />

    <footer class="actions">
      <Dialog.Root v-model:open="deleteDialogOpen" role="alertdialog">
        <Dialog.Trigger type="button" class="danger-button" :disabled="busy">
          <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Eliminar
        </Dialog.Trigger>
        <Teleport to="body">
          <Dialog.Backdrop class="dialog-backdrop" />
          <Dialog.Positioner class="dialog-positioner">
            <Dialog.Content class="dialog">
              <Dialog.Title class="dialog-title"
                >¿Eliminar «{{ macro.name }}»?</Dialog.Title
              >
              <Dialog.Description class="dialog-desc">
                Se borrarán sus pasos y disparadores. Esta acción no se puede
                deshacer.
              </Dialog.Description>
              <div class="dialog-actions">
                <Dialog.CloseTrigger type="button" class="ghost-button"
                  >Cancelar</Dialog.CloseTrigger
                >
                <ark.button
                  type="button"
                  class="danger-button danger-button--solid"
                  :disabled="busy"
                  @click="confirmRemove"
                >
                  <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  Eliminar
                </ark.button>
              </div>
            </Dialog.Content>
          </Dialog.Positioner>
        </Teleport>
      </Dialog.Root>
      <span class="spacer" />
      <span v-if="!stepsValid" class="hint hint--error"
        >Hay pasos incompletos</span
      >
      <span v-else-if="dirty" class="hint"
        >Guarda para reproducir los cambios</span
      >
      <ark.button
        type="button"
        class="ghost-button"
        :disabled="!dirty"
        @click="discard"
      >
        <Undo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Descartar
      </ark.button>
      <ark.button type="submit" class="secondary-button" :disabled="!canSave">
        <Save :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Guardar
      </ark.button>
      <ark.button
        v-if="playing"
        type="button"
        class="primary-button"
        @click="emit('stop')"
      >
        <Square :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Detener
      </ark.button>
      <ark.button
        v-else
        type="button"
        class="primary-button"
        :disabled="busy || dirty || macro.steps.length === 0"
        @click="emit('play', macro.id)"
      >
        <Play :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Reproducir
      </ark.button>
    </footer>
  </form>
</template>

<style scoped>
.editor {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.editor-header {
  display: flex;
  gap: 12px;
  align-items: baseline;
}

.name-input {
  flex: 1;
  padding: 4px 0;
  border: none;
  border-bottom: 1px solid transparent;
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: 1.3rem;
  font-weight: 600;
}

.name-input:focus {
  border-bottom-color: var(--accent);
  outline: none;
}

.name-input[data-invalid] {
  border-bottom-color: var(--danger);
}

.meta {
  color: var(--text-muted);
  font-size: 0.85rem;
  white-space: nowrap;
}

.cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 12px;
}

.card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 14px;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--surface);
}

.card h3 {
  margin: 0;
  font-size: 0.95rem;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 0.85rem;
}

.field small {
  color: var(--text-muted);
}

.inline {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
}

.exe {
  flex: 1;
  min-width: 140px;
}

.exe-control {
  position: relative;
  display: flex;
}

.exe-input {
  box-sizing: border-box;
  width: 100%;
  padding: 4px 26px 4px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
}

.exe-input[data-invalid] {
  border-color: var(--danger);
}

.exe-trigger {
  position: absolute;
  top: 50%;
  right: 4px;
  display: grid;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  translate: 0 -50%;
}

.delay-input {
  width: 80px;
}

.unit {
  color: var(--text-muted);
}

.chips {
  display: flex;
  gap: 4px;
}

.chip {
  padding: 4px 8px;
  border: 1px solid var(--border);
  border-radius: 999px;
  font-size: 0.8rem;
  cursor: pointer;
}

.chip[data-state="checked"] {
  border-color: var(--accent);
  background: color-mix(in srgb, var(--accent) 15%, transparent);
}

.chip[data-focus-visible] {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.switch {
  display: inline-flex;
  gap: 8px;
  align-items: center;
  cursor: pointer;
}

.switch-control {
  display: flex;
  align-items: center;
  width: 30px;
  height: 16px;
  padding: 2px;
  border-radius: 999px;
  background: var(--border);
  transition: background 0.15s;
}

.switch-control[data-state="checked"] {
  background: var(--accent);
}

.switch-control[data-focus-visible] {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.switch-thumb {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: #fff;
  transition: translate 0.15s;
}

.switch-thumb[data-state="checked"] {
  translate: 14px 0;
}

.actions {
  position: sticky;
  bottom: 0;
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 12px 0;
  border-top: 1px solid var(--border);
  background: var(--background);
}

.spacer {
  flex: 1;
}

.hint {
  color: var(--text-muted);
  font-size: 0.8rem;
}

.hint--error {
  color: var(--danger);
}

.dialog-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.35);
}

.dialog-positioner {
  position: fixed;
  inset: 0;
  display: grid;
  place-items: center;
}

.dialog {
  width: min(400px, calc(100vw - 48px));
  padding: 18px 20px;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--surface);
  color: var(--text);
  box-shadow: 0 16px 48px rgba(0, 0, 0, 0.3);
  outline: none;
}

.dialog[data-state="open"] {
  animation: dialog-in 0.15s ease-out;
}

@keyframes dialog-in {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
}

.dialog-title {
  margin: 0;
  font-size: 1rem;
  font-weight: 600;
  overflow-wrap: anywhere;
}

.dialog-desc {
  margin: 6px 0 16px;
  color: var(--text-muted);
  font-size: 0.85rem;
}

.dialog-actions {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
}

.danger-button--solid {
  background: var(--danger);
  color: #fff;
  font-weight: 600;
}

.danger-button--solid:hover:not(:disabled) {
  background: color-mix(in srgb, var(--danger) 85%, #000);
}
</style>
