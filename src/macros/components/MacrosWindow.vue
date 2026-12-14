<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { createToaster } from "@ark-ui/vue/toast";
import { Circle, Plus, Square, Workflow } from "@lucide/vue";
import { computed, ref } from "vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import { useMacros } from "../composables/useMacros";
import { ICON_SIZE, ICON_STROKE, STOP_SHORTCUT_KEYS } from "../constants";
import { MacroActivity } from "../types/macro";
import CheckboxField from "./CheckboxField.vue";
import MacroEditor from "./MacroEditor.vue";
import MacroList from "./MacroList.vue";

const toaster = createToaster({
  placement: "bottom-end",
  gap: 8,
  offsets: "16px",
});

const {
  macros,
  selectedId,
  selected,
  status,
  playingId,
  busy,
  create,
  save,
  remove,
  record,
  play,
  stop,
} = useMacros((title, error) =>
  toaster.error({ title, description: String(error) }),
);

const recordMouseMoves = ref(true);
const playingName = computed(
  () => macros.value.find((m) => m.id === playingId.value)?.name ?? null,
);
</script>

<template>
  <div class="window">
    <header class="topbar">
      <span class="logo"
        ><Workflow :size="ICON_SIZE" :stroke-width="ICON_STROKE"
      /></span>
      <div class="title">
        <h1>Macros</h1>
        <p>
          Graba teclado y ratón. Detén la grabación o cualquier macro con
          <kbd v-for="k in STOP_SHORTCUT_KEYS" :key="k">{{ k }}</kbd>
        </p>
      </div>
      <span class="spacer" />
      <CheckboxField v-model="recordMouseMoves" :disabled="busy"
        >Incluir movimientos del ratón</CheckboxField
      >
      <ark.button type="button" class="secondary-button" @click="create">
        <Plus :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Nueva macro
      </ark.button>
      <ark.button
        type="button"
        class="record-button"
        :disabled="busy"
        @click="record(recordMouseMoves)"
      >
        <Circle
          :size="ICON_SIZE"
          :stroke-width="ICON_STROKE"
          fill="currentColor"
        />
        Grabar
      </ark.button>
    </header>

    <div
      v-if="status.state === MacroActivity.Playing"
      class="status-bar"
      role="status"
    >
      Reproduciendo <strong>{{ playingName ?? "macro" }}</strong>
      <ark.button type="button" class="ghost-button" @click="stop">
        <Square :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Detener
      </ark.button>
    </div>

    <div class="body">
      <aside class="sidebar">
        <MacroList
          v-if="macros.length > 0"
          v-model:selected-id="selectedId"
          :macros="macros"
          :playing-id="playingId"
        />
        <p v-else class="empty-list">Sin macros guardadas.</p>
      </aside>

      <main class="content">
        <MacroEditor
          v-if="selected"
          :key="selected.id"
          :macro="selected"
          :playing="playingId === selected.id"
          :busy="busy"
          @save="save"
          @play="play"
          @stop="stop"
          @remove="remove"
        />
        <div v-else class="empty">
          <Workflow :size="40" :stroke-width="1.5" />
          <h2>Aún no hay macros</h2>
          <p>
            Crea una <strong>Nueva macro</strong> y añade los pasos a mano
            (clics, texto, teclas, esperas…), o pulsa <strong>Grabar</strong>,
            realiza las acciones y termina con
            <kbd v-for="k in STOP_SHORTCUT_KEYS" :key="k">{{ k }}</kbd
            >. Después podrás asignarle un atajo o una aplicación que la inicie.
          </p>
        </div>
      </main>
    </div>

    <ErrorToaster :toaster="toaster" />
  </div>
</template>

<style>
:root {
  --background: #f6f6f8;
  --surface: #ffffff;
  --field: #ffffff;
  --hover: rgba(0, 0, 0, 0.05);
  --border: rgba(0, 0, 0, 0.1);
  --text: #16161a;
  --text-muted: rgba(22, 22, 26, 0.62);
  --accent: #005fb8;
  --danger: #c42b1c;
  font-family: "Geist Variable", "Segoe UI", sans-serif;
  font-size: 14px;
  color: var(--text);
  background: var(--background);
  -webkit-font-smoothing: antialiased;
  color-scheme: light dark;
}

@media (prefers-color-scheme: dark) {
  :root {
    --background: #1b1b20;
    --surface: #24242b;
    --field: #1f1f25;
    --hover: rgba(255, 255, 255, 0.06);
    --border: rgba(255, 255, 255, 0.1);
    --text: #f5f5f7;
    --text-muted: rgba(245, 245, 247, 0.62);
    --accent: #4cc2ff;
    --danger: #ff6b5e;
  }
}

html,
body,
#app {
  height: 100%;
  margin: 0;
}

kbd {
  padding: 0 5px;
  border: 1px solid var(--border);
  border-bottom-width: 2px;
  border-radius: 4px;
  background: var(--surface);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.75rem;
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.5;
}

:is(button, input, textarea):focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}

/* ---------- Desplegables de Ark (Select, Combobox), teletransportados al body ---------- */

.popover {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: var(--reference-width);
  max-height: min(var(--available-height, 320px), 320px);
  padding: 4px;
  overflow-y: auto;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  color: var(--text);
  font-size: 0.85rem;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
  outline: none;
}

.popover[data-state="open"] {
  animation: popover-in 0.12s ease-out;
}

@keyframes popover-in {
  from {
    opacity: 0;
    transform: scale(0.97);
  }
}

.popover-group-label {
  padding: 6px 8px 2px;
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 600;
  text-transform: uppercase;
}

.popover-item {
  display: flex;
  gap: 8px;
  align-items: center;
  justify-content: space-between;
  padding: 5px 8px;
  border-radius: 5px;
  cursor: pointer;
}

.popover-item[data-highlighted] {
  background: var(--hover);
}

.popover-item[data-state="checked"] {
  color: var(--accent);
}

.popover-empty {
  padding: 8px;
  color: var(--text-muted);
}

.icon-button,
.ghost-button,
.secondary-button,
.primary-button,
.danger-button {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  justify-content: center;
  border: 1px solid transparent;
  border-radius: 8px;
  color: inherit;
  font: inherit;
  cursor: pointer;
}

.icon-button {
  width: 30px;
  height: 30px;
  padding: 0;
  background: transparent;
  color: var(--text-muted);
}

.ghost-button,
.secondary-button,
.primary-button,
.danger-button {
  padding: 7px 12px;
}

.ghost-button {
  background: transparent;
}

.icon-button:hover:not(:disabled),
.ghost-button:hover:not(:disabled) {
  background: var(--hover);
}

.secondary-button {
  border-color: var(--border);
  background: var(--surface);
}

.primary-button {
  background: var(--accent);
  color: #fff;
  font-weight: 600;
}

.danger-button {
  background: transparent;
  color: var(--danger);
}

.danger-button:hover:not(:disabled) {
  background: color-mix(in srgb, var(--danger) 12%, transparent);
}
</style>

<style scoped>
.window {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.topbar {
  display: flex;
  gap: 12px;
  align-items: center;
  padding: 14px 20px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
}

.logo {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border-radius: 10px;
  background: linear-gradient(135deg, #16c60c, #0078d4);
  color: #fff;
}

.title h1 {
  margin: 0;
  font-size: 1.1rem;
}

.title p {
  display: flex;
  gap: 3px;
  align-items: center;
  margin: 2px 0 0;
  color: var(--text-muted);
  font-size: 0.8rem;
}

.spacer {
  flex: 1;
}

.record-button {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  padding: 8px 14px;
  border: none;
  border-radius: 8px;
  background: #e81123;
  color: #fff;
  font: inherit;
  font-weight: 600;
  cursor: pointer;
}

.record-button:hover:not(:disabled) {
  background: #c50f1f;
}

.status-bar {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 8px 20px;
  background: color-mix(in srgb, #16a34a 14%, var(--background));
  font-size: 0.85rem;
}

.body {
  display: grid;
  flex: 1;
  grid-template-columns: 260px 1fr;
  min-height: 0;
}

.sidebar {
  padding: 12px;
  overflow-y: auto;
  border-right: 1px solid var(--border);
}

.empty-list {
  padding: 8px;
  color: var(--text-muted);
}

.content {
  padding: 20px 24px 0;
  overflow-y: auto;
}

.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  max-width: 420px;
  margin: 80px auto 0;
  color: var(--text-muted);
  text-align: center;
}

.empty h2 {
  margin: 12px 0 4px;
  color: var(--text);
  font-size: 1.1rem;
}

.empty p {
  line-height: 1.6;
}

/* ---------- Tema del aviso de error ---------- */

.window :deep(.toast) {
  gap: 8px;
  width: 360px;
  border: 1px solid rgba(232, 17, 35, 0.35);
  border-radius: 12px;
  background: color-mix(in srgb, #e81123 10%, var(--surface));
  color: var(--danger);
  font-size: 0.85rem;
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.18);
}

.window :deep(.toast-desc),
.window :deep(.toast-close) {
  color: var(--text-muted);
}

.window :deep(.toast-close:hover) {
  background: var(--hover);
}
</style>
