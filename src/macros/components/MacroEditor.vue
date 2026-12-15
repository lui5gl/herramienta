<script setup lang="ts">
import { Combobox, createListCollection } from "@ark-ui/vue/combobox";
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import { Menu } from "@ark-ui/vue/menu";
import { SegmentGroup } from "@ark-ui/vue/segment-group";
import { Switch } from "@ark-ui/vue/switch";
import {
  AppWindow,
  ChevronDown,
  Clock,
  Ellipsis,
  Gauge,
  History,
  Keyboard,
  ListOrdered,
  Play,
  Save,
  Share2,
  Square,
  Trash2,
  Undo2,
  Zap,
} from "@lucide/vue";
import { computed, ref, toRaw, watch } from "vue";
import ShareDialog from "../../shared/components/ShareDialog.vue";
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
import {
  formatDuration,
  hotkeyKeys,
  macroAccentVars,
  macroDurationMs,
  macroInitial,
  stepIssue,
} from "../format";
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
  loadShareCode: (id: number) => Promise<string>;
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
const shareOpen = ref(false);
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
const STAT_ICON_SIZE = 13;
const playDisabledReason = computed(() => {
  if (props.macro.steps.length === 0) return "Añade pasos para reproducir";
  if (dirty.value) return "Guarda los cambios para reproducir";
  if (props.busy) return "Hay otra grabación o reproducción en curso";
  return null;
});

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

function onMenuSelect(details: { value: string }): void {
  if (details.value === "share") {
    shareOpen.value = true;
  } else if (details.value === "delete") {
    deleteDialogOpen.value = true;
  }
}

function confirmRemove(): void {
  deleteDialogOpen.value = false;
  emit("remove", props.macro.id);
}
</script>

<template>
  <form class="editor" @submit.prevent="canSave && emit('save', draft)">
    <div class="scroll">
      <section class="hero" :style="macroAccentVars(macro.id)">
        <span class="hero-avatar" aria-hidden="true">{{
          macroInitial(draft.name)
        }}</span>
        <div class="hero-main">
          <Field.Root :invalid="!nameValid">
            <Field.Label class="visually-hidden">Nombre de la macro</Field.Label>
            <Field.Input
              v-model="draft.name"
              class="name-input"
              :maxlength="MACRO_NAME_MAX_CHARS"
            />
          </Field.Root>
          <div class="stats">
            <span class="stat">
              <ListOrdered :size="STAT_ICON_SIZE" :stroke-width="ICON_STROKE" />
              <strong>{{ draft.steps.length }}</strong> pasos
            </span>
            <span class="stat">
              <Clock :size="STAT_ICON_SIZE" :stroke-width="ICON_STROKE" />
              <strong>{{ duration }}</strong>
            </span>
            <span class="stat">
              <History :size="STAT_ICON_SIZE" :stroke-width="ICON_STROKE" />
              v{{ macro.revision }}
            </span>
            <span v-if="draft.hotkey" class="stat">
              <Keyboard :size="STAT_ICON_SIZE" :stroke-width="ICON_STROKE" />
              <kbd v-for="k in hotkeyKeys(draft.hotkey)" :key="k">{{ k }}</kbd>
            </span>
            <span v-if="draft.appTrigger?.exeName" class="stat">
              <AppWindow :size="STAT_ICON_SIZE" :stroke-width="ICON_STROKE" />
              {{ draft.appTrigger.exeName }}
            </span>
          </div>
        </div>
        <ark.button
          v-if="playing"
          type="button"
          class="play-button play-button--stop"
          @click="emit('stop')"
        >
          <span class="play-icon"
            ><Square :size="14" :stroke-width="0" fill="currentColor"
          /></span>
          Detener
        </ark.button>
        <ark.button
          v-else
          type="button"
          class="play-button"
          :disabled="playDisabledReason !== null"
          :title="playDisabledReason ?? 'Reproducir la macro'"
          @click="emit('play', macro.id)"
        >
          <span class="play-icon"
            ><Play :size="14" :stroke-width="0" fill="currentColor"
          /></span>
          Reproducir
        </ark.button>
      </section>

      <div class="cards">
        <section class="card">
          <h3>
            <Gauge :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            Reproducción
          </h3>
          <div class="field">
            <span class="label">Velocidad</span>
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
            <span class="label">Repeticiones</span>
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
          <h3>
            <Zap :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            Disparadores
          </h3>
          <div class="field">
            <span class="label">Atajo de teclado</span>
            <HotkeyInput v-model="draft.hotkey" />
            <small>Inicia la macro; pulsarlo de nuevo la detiene.</small>
          </div>
          <div class="field field--divided">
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
    </div>

    <footer class="actions" :class="{ 'actions--dirty': dirty }">
      <Dialog.Root v-model:open="deleteDialogOpen" role="alertdialog" lazy-mount unmount-on-exit>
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
      <ShareDialog
        v-model:open="shareOpen"
        subject="la macro"
        :load="() => loadShareCode(macro.id)"
      />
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
      <ark.button type="submit" class="primary-button" :disabled="!canSave">
        <Save :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Guardar
      </ark.button>
      <Menu.Root @select="onMenuSelect">
        <Menu.Trigger class="icon-button" aria-label="Más acciones" title="Más acciones">
          <Ellipsis :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Menu.Trigger>
        <Teleport to="body">
          <Menu.Positioner>
            <Menu.Content class="popover popover--menu">
              <Menu.Item
                value="share"
                class="popover-item popover-item--action"
                :disabled="dirty"
              >
                <Share2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                Compartir
              </Menu.Item>
              <Menu.Separator class="popover-separator" />
              <Menu.Item
                value="delete"
                class="popover-item popover-item--action popover-item--danger"
                :disabled="busy"
              >
                <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                Eliminar
              </Menu.Item>
            </Menu.Content>
          </Menu.Positioner>
        </Teleport>
      </Menu.Root>
    </footer>
  </form>
</template>

<style scoped>
.editor {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 16px;
  width: 100%;
  min-height: 0;
  max-width: 1100px;
  margin: 0 auto;
}

/* Solo el contenido se desplaza; la barra de acciones queda fija debajo sin tapar nada */
.scroll {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 16px;
  min-height: 0;
  margin-inline: -4px -16px;
  padding: 2px 16px 4px 4px;
  overflow-y: auto;
  scrollbar-gutter: stable;
}

/* Sin esto los bloques con overflow propio (lista de pasos) se aplastan en vez de desplazarse */
.scroll > * {
  flex-shrink: 0;
}

/* ---------- Cabecera de la macro ---------- */

.hero {
  position: relative;
  display: flex;
  gap: 16px;
  align-items: center;
  padding: 18px 20px;
  overflow: hidden;
  border: 1px solid var(--border);
  border-radius: 16px;
  background:
    radial-gradient(420px 180px at 0% 0%, color-mix(in srgb, var(--macro-a) 18%, transparent), transparent 70%),
    radial-gradient(420px 200px at 100% 100%, color-mix(in srgb, var(--macro-b) 16%, transparent), transparent 70%),
    var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.hero-avatar {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 56px;
  height: 56px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 16px;
  background: linear-gradient(135deg, var(--macro-a), var(--macro-b));
  color: #fff;
  font-size: 1.5rem;
  font-weight: 700;
  box-shadow:
    0 10px 24px color-mix(in srgb, var(--macro-b) 35%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.hero-main {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.stats {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.stat {
  display: inline-flex;
  gap: 5px;
  align-items: center;
  height: 24px;
  padding: 0 9px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: color-mix(in srgb, var(--surface) 70%, transparent);
  color: var(--text-muted);
  font-size: 0.76rem;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.stat strong {
  color: var(--text);
  font-weight: 600;
}

.stat kbd {
  font-size: 0.68rem;
}

.play-button {
  display: inline-flex;
  flex-shrink: 0;
  gap: 10px;
  align-items: center;
  height: 46px;
  padding: 0 20px 0 8px;
  border: none;
  border-radius: 999px;
  background: linear-gradient(135deg, var(--macro-a), var(--macro-b));
  color: #fff;
  font: inherit;
  font-size: 0.95rem;
  font-weight: 650;
  box-shadow: 0 8px 22px color-mix(in srgb, var(--macro-b) 40%, transparent);
  cursor: pointer;
  transition:
    transform 0.15s ease,
    box-shadow 0.15s ease,
    filter 0.15s ease;
}

.play-button:hover:not(:disabled) {
  box-shadow: 0 12px 28px color-mix(in srgb, var(--macro-b) 50%, transparent);
  transform: translateY(-1px);
}

.play-button:active:not(:disabled) {
  transform: scale(0.98);
}

.play-button:disabled {
  box-shadow: none;
  filter: grayscale(0.7);
}

.play-button--stop {
  background: linear-gradient(135deg, #16a34a, #0d9488);
  box-shadow: 0 8px 22px color-mix(in srgb, #16a34a 40%, transparent);
}

.play-icon {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.22);
}

.play-button--stop .play-icon {
  animation: ring 1.4s ease-out infinite;
}

@keyframes ring {
  0% {
    box-shadow: 0 0 0 0 rgba(255, 255, 255, 0.5);
  }
  100% {
    box-shadow: 0 0 0 10px transparent;
  }
}

.name-input {
  box-sizing: border-box;
  width: 100%;
  margin-left: -8px;
  padding: 2px 8px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: 1.45rem;
  font-weight: 650;
  letter-spacing: -0.02em;
}

.name-input:hover {
  border-color: var(--border);
}

.name-input:focus {
  border-color: var(--accent);
  background: var(--field);
  outline: none;
}

.name-input[data-invalid] {
  border-color: var(--danger);
}

.cards {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
  gap: 14px;
}

.card {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 18px;
  border: 1px solid var(--border);
  border-radius: 16px;
  background: var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.card h3 {
  display: flex;
  gap: 8px;
  align-items: center;
  margin: 0;
  font-size: 0.92rem;
  font-weight: 600;
}

.card h3 :deep(svg) {
  color: var(--accent);
}

.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: 0.85rem;
}

.field--divided {
  padding-top: 14px;
  border-top: 1px solid var(--border);
}

.label {
  color: var(--text-muted);
  font-size: 0.78rem;
  font-weight: 500;
}

.field small {
  color: var(--text-muted);
  font-size: 0.76rem;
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
  gap: 2px;
  padding: 2px;
  border-radius: 8px;
  background: var(--hover);
}

.chip {
  min-width: 30px;
  padding: 4px 6px;
  border-radius: 6px;
  color: var(--text-muted);
  font-size: 0.8rem;
  font-variant-numeric: tabular-nums;
  text-align: center;
  cursor: pointer;
}

.chip:hover {
  color: var(--text);
}

.chip[data-state="checked"] {
  background: var(--surface);
  color: var(--text);
  font-weight: 600;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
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
  background: var(--accent-fill);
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

/* Se resalta cuando hay cambios sin guardar */
.actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
  align-items: center;
  margin: 0 0 16px;
  container-type: inline-size;
  padding: 8px 8px 8px 10px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: color-mix(in srgb, var(--surface) 94%, transparent);
  backdrop-filter: blur(16px) saturate(160%);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.1);
  transition:
    border-color 0.2s ease,
    box-shadow 0.2s ease;
}

.actions--dirty {
  border-color: color-mix(in srgb, var(--accent) 45%, transparent);
  box-shadow:
    0 10px 30px rgba(0, 0, 0, 0.12),
    0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
}

.spacer {
  flex: 1;
}

.hint {
  color: var(--text-muted);
  font-size: 0.8rem;
  white-space: nowrap;
}

/* Umbral = ancho que necesitan los botones más el aviso; por debajo solo lo leen los lectores de pantalla */
@container (max-width: 680px) {
  .hint {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
}

.hint--error {
  color: var(--danger);
}
</style>
