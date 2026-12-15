<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { createToaster } from "@ark-ui/vue/toast";
import { Circle, Download, MousePointerClick, Plus, Square, Workflow } from "@lucide/vue";
import { computed, ref } from "vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import ImportDialog from "../../shared/components/ImportDialog.vue";
import "../../shared/styles/window.css";
import type { ImportPreviewView } from "../../shared/types/share";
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
  importCode,
  exportCode,
  previewImport,
} = useMacros((title, error) =>
  toaster.error({ title, description: String(error) }),
);

async function previewForDialog(code: string): Promise<ImportPreviewView> {
  const preview = await previewImport(code);
  return {
    name: preview.name,
    detail: `${preview.stepCount} pasos · sin atajo ni disparador`,
    revision: preview.revision,
    status: preview.status,
    local: preview.local,
  };
}

const importOpen = ref(false);
const recordMouseMoves = ref(true);
const recording = computed(() => status.value.state === MacroActivity.Recording);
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
      <h1 class="title">Macros</h1>
      <span class="spacer" />
      <div class="status" :class="`status--${status.state}`" role="status">
        <span class="status-dot" />
        <template v-if="status.state === MacroActivity.Playing">
          Reproduciendo <strong>{{ playingName ?? "macro" }}</strong>
        </template>
        <template v-else-if="recording">Grabando… termina con</template>
        <template v-else>Listo · detener con</template>
        <span v-if="status.state !== MacroActivity.Playing" class="status-keys">
          <kbd v-for="k in STOP_SHORTCUT_KEYS" :key="k">{{ k }}</kbd>
        </span>
        <ark.button
          v-else
          type="button"
          class="status-stop"
          aria-label="Detener reproducción"
          @click="stop"
        >
          <Square :size="12" :stroke-width="0" fill="currentColor" />
        </ark.button>
      </div>
      <div class="record-group">
        <CheckboxField v-model="recordMouseMoves" :disabled="busy"
          >Movimientos del mouse</CheckboxField
        >
        <ark.button
          type="button"
          class="record-button"
          :class="{ 'record-button--live': recording }"
          :disabled="busy"
          @click="record(recordMouseMoves)"
        >
          <span class="record-dot"
            ><Circle :size="10" :stroke-width="0" fill="currentColor"
          /></span>
          {{ recording ? "Grabando" : "Grabar" }}
        </ark.button>
      </div>
    </header>

    <div class="body">
      <aside class="sidebar">
        <div class="sidebar-head">
          <span class="sidebar-label">Biblioteca</span>
          <span class="sidebar-count">{{ macros.length }}</span>
        </div>
        <div class="sidebar-actions">
          <ark.button type="button" class="primary-button" @click="create">
            <Plus :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            Nueva
          </ark.button>
          <ark.button type="button" class="secondary-button" @click="importOpen = true">
            <Download :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            Importar
          </ark.button>
          <ImportDialog
            v-model:open="importOpen"
            subject="una macro"
            :preview="previewForDialog"
            :apply="importCode"
          />
        </div>
        <div class="sidebar-list">
          <MacroList
            v-if="macros.length > 0"
            v-model:selected-id="selectedId"
            :macros="macros"
            :playing-id="playingId"
          />
          <p v-else class="empty-list">Sin macros guardadas.</p>
        </div>
      </aside>

      <main class="content">
        <MacroEditor
          v-if="selected"
          :key="selected.id"
          :macro="selected"
          :playing="playingId === selected.id"
          :busy="busy"
          :load-share-code="exportCode"
          @save="save"
          @play="play"
          @stop="stop"
          @remove="remove"
        />
        <div v-else class="empty">
          <span class="empty-icon"
            ><Workflow :size="30" :stroke-width="1.75"
          /></span>
          <h2>Automatiza tu primera tarea</h2>
          <p>
            Graba lo que haces o constrúyelo paso a paso. Después podrás
            lanzarlo con un atajo o al abrir una aplicación.
          </p>
          <div class="empty-options">
            <ark.button
              type="button"
              class="empty-option"
              :disabled="busy"
              @click="record(recordMouseMoves)"
            >
              <span class="empty-option-icon empty-option-icon--record"
                ><Circle :size="14" :stroke-width="0" fill="currentColor"
              /></span>
              <strong>Grabar acciones</strong>
              <small
                >Termina con
                <kbd v-for="k in STOP_SHORTCUT_KEYS" :key="k">{{ k }}</kbd></small
              >
            </ark.button>
            <ark.button type="button" class="empty-option" @click="create">
              <span class="empty-option-icon"
                ><MousePointerClick :size="16" :stroke-width="ICON_STROKE"
              /></span>
              <strong>Crear a mano</strong>
              <small>Clics, texto, teclas y esperas</small>
            </ark.button>
          </div>
        </div>
      </main>
    </div>

    <ErrorToaster :toaster="toaster" />
  </div>
</template>

<style scoped>
.window {
  display: flex;
  flex-direction: column;
  height: 100%;
}

/* Halo de color de fondo: da profundidad sin competir con el contenido */
.window {
  background:
    radial-gradient(900px 420px at 100% -10%, color-mix(in srgb, #8b5cf6 12%, transparent), transparent 70%),
    radial-gradient(700px 380px at 0% 110%, color-mix(in srgb, #4c8cff 10%, transparent), transparent 70%),
    var(--background);
}

.topbar {
  position: relative;
  z-index: 2;
  display: flex;
  gap: 10px;
  align-items: center;
  min-height: 48px;
  padding: 0 14px 0 10px;
  border-bottom: 1px solid var(--border);
  background: color-mix(in srgb, var(--surface) 78%, transparent);
  backdrop-filter: blur(16px) saturate(160%);
}

.logo {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 28px;
  height: 28px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 8px;
  background: linear-gradient(135deg, #4c8cff, #8b5cf6);
  color: #fff;
  box-shadow:
    0 6px 16px color-mix(in srgb, #8b5cf6 35%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.title {
  min-width: 0;
  margin: 0;
  font-size: 0.95rem;
  font-weight: 650;
  letter-spacing: -0.015em;
}

.spacer {
  flex: 1;
}

/* ---------- Indicador de actividad ---------- */

.status {
  --status-color: #16a34a;
  display: inline-flex;
  flex-shrink: 0;
  gap: 6px;
  align-items: center;
  height: 26px;
  padding: 0 6px 0 10px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface);
  color: var(--text-muted);
  font-size: 0.78rem;
  white-space: nowrap;
}

.status--recording {
  --status-color: #e81123;
  border-color: color-mix(in srgb, #e81123 35%, transparent);
  background: color-mix(in srgb, #e81123 8%, var(--surface));
  color: var(--text);
}

.status--playing {
  border-color: color-mix(in srgb, #16a34a 35%, transparent);
  background: color-mix(in srgb, #16a34a 8%, var(--surface));
  color: var(--text);
}

.status-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: var(--status-color);
}

.status--recording .status-dot,
.status--playing .status-dot {
  animation: pulse 1.2s ease-out infinite;
}

.status-keys {
  display: inline-flex;
  gap: 3px;
  margin-right: 4px;
}

.status-stop {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: none;
  border-radius: 50%;
  background: #16a34a;
  color: #fff;
  cursor: pointer;
}

@keyframes pulse {
  0% {
    box-shadow: 0 0 0 0 color-mix(in srgb, var(--status-color) 60%, transparent);
  }
  100% {
    box-shadow: 0 0 0 7px transparent;
  }
}

/* ---------- Grabación ---------- */

.record-group {
  display: flex;
  flex-shrink: 0;
  gap: 12px;
  align-items: center;
  height: 40px;
  padding: 0 4px 0 12px;
  box-sizing: border-box;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: var(--surface);
  white-space: nowrap;
}

.record-button {
  display: inline-flex;
  gap: 8px;
  align-items: center;
  height: 30px;
  padding: 0 14px 0 10px;
  border: none;
  border-radius: 8px;
  background: linear-gradient(180deg, #f43f5e, #e11d48);
  color: #fff;
  font: inherit;
  font-weight: 600;
  box-shadow: 0 4px 12px color-mix(in srgb, #e11d48 35%, transparent);
  cursor: pointer;
  transition:
    transform 0.12s ease,
    box-shadow 0.12s ease;
}

.record-button:hover:not(:disabled) {
  box-shadow: 0 6px 18px color-mix(in srgb, #e11d48 45%, transparent);
  transform: translateY(-1px);
}

.record-button:active:not(:disabled) {
  transform: translateY(0) scale(0.98);
}

.record-dot {
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.22);
}

.record-button--live:disabled {
  opacity: 1;
}

.record-button--live .record-dot {
  animation: blink 1s steps(2, start) infinite;
}

@keyframes blink {
  to {
    visibility: hidden;
  }
}

/* ---------- Biblioteca ---------- */

.body {
  display: grid;
  flex: 1;
  grid-template-columns: 264px 1fr;
  min-height: 0;
}

.sidebar {
  display: flex;
  flex-direction: column;
  min-height: 0;
  border-right: 1px solid var(--border);
  background: color-mix(in srgb, var(--surface) 55%, transparent);
}

.sidebar-head {
  display: flex;
  gap: 8px;
  align-items: center;
  padding: 18px 16px 10px;
}

.sidebar-label {
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 650;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.sidebar-count {
  padding: 0 7px;
  border-radius: 999px;
  background: var(--hover);
  color: var(--text-muted);
  font-size: 0.72rem;
  font-variant-numeric: tabular-nums;
  line-height: 1.6;
}

.sidebar-actions {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  padding: 0 12px 12px;
  border-bottom: 1px solid var(--border);
}

.sidebar-list {
  flex: 1;
  padding: 10px 8px 12px;
  overflow-y: auto;
}

.empty-list {
  margin: 0;
  padding: 8px;
  color: var(--text-muted);
  font-size: 0.85rem;
}

.content {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 24px 32px 0;
  overflow-y: auto;
}

/* ---------- Estado vacío ---------- */

.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  max-width: 520px;
  margin: 72px auto 0;
  color: var(--text-muted);
  text-align: center;
}

.empty-icon {
  display: grid;
  place-items: center;
  width: 64px;
  height: 64px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 20px;
  background: linear-gradient(135deg, #4c8cff, #8b5cf6);
  color: #fff;
  box-shadow: 0 12px 32px color-mix(in srgb, #8b5cf6 35%, transparent);
}

.empty h2 {
  margin: 18px 0 6px;
  color: var(--text);
  font-size: 1.25rem;
  font-weight: 650;
  letter-spacing: -0.015em;
}

.empty p {
  margin: 0 0 24px;
  line-height: 1.6;
}

.empty-options {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  width: 100%;
}

.empty-option {
  display: flex;
  flex-direction: column;
  gap: 4px;
  align-items: flex-start;
  padding: 16px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--surface);
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition:
    border-color 0.15s ease,
    transform 0.15s ease,
    box-shadow 0.15s ease;
}

.empty-option:hover:not(:disabled) {
  border-color: color-mix(in srgb, var(--accent) 50%, transparent);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.08);
  transform: translateY(-2px);
}

.empty-option strong {
  color: var(--text);
  font-weight: 600;
}

.empty-option small {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 3px;
  align-items: center;
  color: var(--text-muted);
  font-size: 0.78rem;
}

.empty-option-icon {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  margin-bottom: 6px;
  border-radius: 10px;
  background: color-mix(in srgb, var(--accent) 14%, transparent);
  color: var(--accent);
}

.empty-option-icon--record {
  background: color-mix(in srgb, #e11d48 14%, transparent);
  color: #e11d48;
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
