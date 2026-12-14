<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Menu } from "@ark-ui/vue/menu";
import { Splitter, useSplitter } from "@ark-ui/vue/splitter";
import { createToaster } from "@ark-ui/vue/toast";
import { ChevronDown, PanelLeftClose, PanelLeftOpen, Plus, SquareTerminal } from "@lucide/vue";
import { computed } from "vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import ImportDialog from "../../shared/components/ImportDialog.vue";
import "../../shared/styles/window.css";
import type { ImportPreviewView } from "../../shared/types/share";
import { useScripts } from "../composables/useScripts";
import {
  ICON_SIZE,
  ICON_STROKE,
  LANGUAGE_INITIALS,
  LANGUAGE_LABELS,
  LANGUAGE_ORDER,
} from "../constants";
import ScriptEditor from "./ScriptEditor.vue";
import ScriptList from "./ScriptList.vue";

const SIDEBAR = "sidebar";
const CONTENT = "content";

const toaster = createToaster({
  placement: "bottom-end",
  gap: 8,
  offsets: "16px",
});

const {
  scripts,
  selectedId,
  selected,
  runs,
  runningIds,
  create,
  save,
  remove,
  run,
  stop,
  lint,
  history,
  exportCode,
  previewImport,
  importCode,
} = useScripts((title, error) =>
  toaster.error({ title, description: String(error) }),
);

// Tamaños en porcentaje del ancho; la barra lateral puede plegarse del todo.
const splitter = useSplitter({
  panels: [
    { id: SIDEBAR, collapsible: true, collapsedSize: 0, minSize: 18, maxSize: 45 },
    { id: CONTENT, minSize: 50 },
  ],
  defaultSize: [26, 74],
});
const sidebarCollapsed = computed(() => splitter.value.isPanelCollapsed(SIDEBAR));

function toggleSidebar(): void {
  if (sidebarCollapsed.value) {
    splitter.value.expandPanel(SIDEBAR);
  } else {
    splitter.value.collapsePanel(SIDEBAR);
  }
}

function onCreateSelect(details: { value: string }): void {
  const language = LANGUAGE_ORDER.find((l) => l === details.value);
  if (language) {
    void create(language);
  }
}

async function previewForDialog(code: string): Promise<ImportPreviewView> {
  const preview = await previewImport(code);
  return {
    name: preview.name,
    detail: `${LANGUAGE_LABELS[preview.language]} · ${preview.lineCount} líneas`,
    revision: preview.revision,
    status: preview.status,
    local: preview.local,
  };
}
</script>

<template>
  <div class="window">
    <header class="topbar">
      <ark.button
        type="button"
        class="icon-button"
        :aria-label="sidebarCollapsed ? 'Mostrar lista' : 'Ocultar lista'"
        :aria-expanded="!sidebarCollapsed"
        @click="toggleSidebar"
      >
        <PanelLeftOpen v-if="sidebarCollapsed" :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        <PanelLeftClose v-else :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
      </ark.button>
      <span class="logo"
        ><SquareTerminal :size="ICON_SIZE" :stroke-width="ICON_STROKE"
      /></span>
      <div class="title">
        <h1>Scripts</h1>
        <p>Guarda y ejecuta scripts de PowerShell y Python</p>
      </div>
      <span class="spacer" />
      <ImportDialog
        subject="un script"
        :preview="previewForDialog"
        :apply="importCode"
        keeps-history
      />
      <Menu.Root @select="onCreateSelect">
        <Menu.Trigger class="primary-button">
          <Plus :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Nuevo script
          <ChevronDown :size="14" :stroke-width="ICON_STROKE" />
        </Menu.Trigger>
        <Teleport to="body">
          <Menu.Positioner>
            <Menu.Content class="popover">
              <Menu.Item
                v-for="language in LANGUAGE_ORDER"
                :key="language"
                :value="language"
                class="popover-item"
              >
                {{ LANGUAGE_LABELS[language] }}
              </Menu.Item>
            </Menu.Content>
          </Menu.Positioner>
        </Teleport>
      </Menu.Root>
    </header>

    <Splitter.RootProvider :value="splitter" class="body">
      <Splitter.Panel
        :id="SIDEBAR"
        class="sidebar"
        :class="{ 'sidebar--collapsed': sidebarCollapsed }"
      >
        <ScriptList
          v-if="scripts.length > 0"
          v-model:selected-id="selectedId"
          :scripts="scripts"
          :running-ids="runningIds"
        />
        <p v-else class="empty-list">Sin scripts guardados.</p>
      </Splitter.Panel>
      <Splitter.ResizeTrigger
        :id="`${SIDEBAR}:${CONTENT}`"
        class="resize"
        aria-label="Redimensionar la lista"
      />
      <Splitter.Panel :id="CONTENT" class="content">
        <ScriptEditor
          v-if="selected"
          :key="selected.id"
          :script="selected"
          :run="runs.get(selected.id) ?? null"
          :lint="lint"
          :load-history="history"
          :load-share-code="exportCode"
          @save="save"
          @run="run"
          @stop="stop"
          @remove="remove"
        />
        <div v-else class="empty">
          <span class="empty-icon"
            ><SquareTerminal :size="30" :stroke-width="1.75"
          /></span>
          <h2>Tu cajón de scripts</h2>
          <p>
            Guarda código que usas a menudo, revísalo con Lint y ejecútalo
            viendo la salida en vivo.
          </p>
          <div class="empty-options">
            <ark.button
              v-for="language in LANGUAGE_ORDER"
              :key="language"
              type="button"
              class="empty-option"
              @click="create(language)"
            >
              <span class="lang-avatar" :class="`lang-avatar--${language}`">{{
                LANGUAGE_INITIALS[language]
              }}</span>
              <strong>Nuevo {{ LANGUAGE_LABELS[language] }}</strong>
              <small>Empieza con un script vacío</small>
            </ark.button>
          </div>
        </div>
      </Splitter.Panel>
    </Splitter.RootProvider>

    <ErrorToaster :toaster="toaster" />
  </div>
</template>

<style>
/* Avatar de lenguaje compartido por lista, editor y estado vacío */
.lang-avatar {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 34px;
  height: 34px;
  border: 1px solid rgba(255, 255, 255, 0.3);
  border-radius: 10px;
  color: #fff;
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.78rem;
  font-weight: 700;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.lang-avatar--powershell {
  background: linear-gradient(135deg, #2b6cb0, #012456);
  box-shadow:
    0 4px 10px color-mix(in srgb, #2b6cb0 30%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.lang-avatar--python {
  background: linear-gradient(135deg, #4b8bbe, #306998);
  color: #ffd43b;
  box-shadow:
    0 4px 10px color-mix(in srgb, #306998 30%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}
</style>

<style scoped>
/* Halo de color de fondo: da profundidad sin competir con el contenido */
.window {
  display: flex;
  flex-direction: column;
  height: 100%;
  background:
    radial-gradient(900px 420px at 100% -10%, color-mix(in srgb, #2b6cb0 14%, transparent), transparent 70%),
    radial-gradient(700px 380px at 0% 110%, color-mix(in srgb, #06b6d4 10%, transparent), transparent 70%),
    var(--background);
}

.topbar {
  position: relative;
  z-index: 2;
  display: flex;
  gap: 12px;
  align-items: center;
  min-height: 64px;
  padding: 0 20px 0 12px;
  border-bottom: 1px solid var(--border);
  background: color-mix(in srgb, var(--surface) 78%, transparent);
  backdrop-filter: blur(16px) saturate(160%);
}

.logo {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 36px;
  height: 36px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 11px;
  background: linear-gradient(135deg, #2b6cb0, #06b6d4);
  color: #fff;
  box-shadow:
    0 6px 16px color-mix(in srgb, #2b6cb0 35%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.title h1 {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 650;
  letter-spacing: -0.015em;
}

.title p {
  margin: 1px 0 0;
  color: var(--text-muted);
  font-size: 0.8rem;
}

.spacer {
  flex: 1;
}

.body {
  display: flex;
  flex: 1;
  min-height: 0;
}

.sidebar {
  box-sizing: border-box;
  padding: 14px 10px;
  overflow-y: auto;
  background: color-mix(in srgb, var(--surface) 55%, transparent);
}

/* Plegada: sin relleno para que no asome contenido */
.sidebar--collapsed {
  padding: 0;
}

/* Zona de agarre ancha con línea fina; resalta al arrastrar o con foco */
.resize {
  position: relative;
  flex-shrink: 0;
  width: 6px;
  margin-inline: -3px;
  padding: 0;
  border: none;
  background: transparent;
  cursor: col-resize;
  outline: none;
  z-index: 1;
}

.resize::before {
  position: absolute;
  inset-block: 0;
  left: 50%;
  width: 1px;
  background: var(--border);
  content: "";
  transition: background 0.15s;
}

.resize:hover::before,
.resize[data-focus]::before,
.resize[data-dragging]::before {
  width: 2px;
  background: var(--accent);
}

.empty-list {
  padding: 8px;
  color: var(--text-muted);
}

.content {
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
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
  background: linear-gradient(135deg, #2b6cb0, #06b6d4);
  color: #fff;
  box-shadow: 0 12px 32px color-mix(in srgb, #2b6cb0 35%, transparent);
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

.empty-option:hover {
  border-color: color-mix(in srgb, var(--accent) 50%, transparent);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.08);
  transform: translateY(-2px);
}

.empty-option strong {
  color: var(--text);
  font-weight: 600;
}

.empty-option small {
  color: var(--text-muted);
  font-size: 0.78rem;
}

.empty-option .lang-avatar {
  margin-bottom: 6px;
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
