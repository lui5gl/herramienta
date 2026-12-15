<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Menu } from "@ark-ui/vue/menu";
import { Splitter, useSplitter } from "@ark-ui/vue/splitter";
import { createToaster } from "@ark-ui/vue/toast";
import {
  ChevronDown,
  Download,
  FileCode,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
} from "@lucide/vue";
import { computed, ref } from "vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import ImportDialog from "../../shared/components/ImportDialog.vue";
import "../../shared/styles/window.css";
import type { ImportPreviewView } from "../../shared/types/share";
import { useScripts } from "../composables/useScripts";
import {
  ICON_SIZE,
  ICON_STROKE,
  LANGUAGE_LABELS,
  LANGUAGE_ORDER,
} from "../constants";
import LanguageIcon from "./LanguageIcon.vue";
import ScriptEditor from "./ScriptEditor.vue";
import ScriptList from "./ScriptList.vue";

const SIDEBAR = "sidebar";
const CONTENT = "content";
const IMPORT_ACTION = "import";
/** Ancho (en %) del riel con solo los iconos, cuando la lista está plegada. */
const RAIL_SIZE = 6;

const importOpen = ref(false);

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
  runRecords,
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
    { id: SIDEBAR, collapsible: true, collapsedSize: RAIL_SIZE, minSize: 18, maxSize: 45 },
    { id: CONTENT, minSize: 50 },
  ],
  defaultSize: [26, 74],
});
const sidebarCollapsed = computed(() => splitter.value.isPanelCollapsed(SIDEBAR));

// Mismo orden que la lista expandida: por lenguaje y luego por nombre.
const railScripts = computed(() =>
  [...scripts.value].sort(
    (a, b) =>
      LANGUAGE_ORDER.indexOf(a.language) - LANGUAGE_ORDER.indexOf(b.language) ||
      a.name.localeCompare(b.name),
  ),
);

function toggleSidebar(): void {
  if (sidebarCollapsed.value) {
    splitter.value.expandPanel(SIDEBAR);
  } else {
    splitter.value.collapsePanel(SIDEBAR);
  }
}

function onCreateSelect(details: { value: string }): void {
  if (details.value === IMPORT_ACTION) {
    importOpen.value = true;
    return;
  }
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
      <span class="logo"
        ><FileCode :size="ICON_SIZE" :stroke-width="ICON_STROKE"
      /></span>
      <h1 class="title">Scripts</h1>
      <span class="spacer" />
      <Menu.Root @select="onCreateSelect">
        <Menu.Trigger class="primary-button">
          <Plus :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Nuevo
          <ChevronDown :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        </Menu.Trigger>
        <Teleport to="body">
          <Menu.Positioner>
            <Menu.Content class="popover popover--menu">
              <Menu.Item
                v-for="language in LANGUAGE_ORDER"
                :key="language"
                :value="language"
                class="popover-item popover-item--action"
              >
                <LanguageIcon class="menu-language" :language="language" />
                {{ LANGUAGE_LABELS[language] }}
              </Menu.Item>
              <Menu.Separator class="popover-separator" />
              <Menu.Item :value="IMPORT_ACTION" class="popover-item popover-item--action">
                <span class="menu-glyph"><Download :size="ICON_SIZE" :stroke-width="ICON_STROKE" /></span>
                Importar con código
              </Menu.Item>
            </Menu.Content>
          </Menu.Positioner>
        </Teleport>
      </Menu.Root>
    </header>
    <ImportDialog
      v-model:open="importOpen"
      subject="un script"
      :preview="previewForDialog"
      :apply="importCode"
      keeps-history
    />

    <Splitter.RootProvider :value="splitter" class="body">
      <Splitter.Panel
        :id="SIDEBAR"
        class="sidebar"
        :class="{ 'sidebar--collapsed': sidebarCollapsed }"
      >
        <div v-if="sidebarCollapsed" class="rail">
          <ark.button
            type="button"
            class="icon-button"
            aria-label="Mostrar lista"
            title="Mostrar lista"
            :aria-expanded="false"
            @click="toggleSidebar"
          >
            <PanelLeftOpen :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </ark.button>
          <ark.button
            v-for="item in railScripts"
            :key="item.id"
            type="button"
            class="rail-item"
            :class="{ 'rail-item--active': item.id === selectedId }"
            :aria-label="item.name"
            :aria-pressed="item.id === selectedId"
            :title="item.name"
            @click="selectedId = item.id"
          >
            <LanguageIcon :language="item.language" />
            <span v-if="runningIds.has(item.id)" class="rail-running" />
          </ark.button>
        </div>
        <template v-else>
          <div class="sidebar-head">
            <span>Scripts guardados</span>
            <ark.button
              type="button"
              class="icon-button"
              aria-label="Ocultar lista"
              title="Ocultar lista"
              :aria-expanded="true"
              @click="toggleSidebar"
            >
              <PanelLeftClose :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
            </ark.button>
          </div>
          <ScriptList
            v-if="scripts.length > 0"
            v-model:selected-id="selectedId"
            :scripts="scripts"
            :running-ids="runningIds"
          />
          <p v-else class="empty-list">Sin scripts guardados.</p>
        </template>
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
          :run-records="runRecords"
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
            ><FileCode :size="24" :stroke-width="1.75"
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
              <LanguageIcon :language="language" />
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
  background: linear-gradient(135deg, #2b6cb0, #06b6d4);
  color: #fff;
  box-shadow:
    0 6px 16px color-mix(in srgb, #2b6cb0 35%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.title {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 650;
  letter-spacing: -0.015em;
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
  padding: 10px 8px;
  overflow-y: auto;
  background: color-mix(in srgb, var(--surface) 55%, transparent);
}

/* Plegada: riel de solo iconos, centrado */
.sidebar--collapsed {
  padding: 10px 0;
  overflow-x: hidden;
}

.rail {
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-items: center;
}

.rail-item {
  position: relative;
  display: grid;
  place-items: center;
  padding: 3px;
  border: 1px solid transparent;
  border-radius: 10px;
  background: transparent;
  cursor: pointer;
}

.rail-item:hover {
  background: var(--hover);
}

.rail-item--active {
  border-color: var(--accent);
  background: var(--surface);
}

.rail-running {
  position: absolute;
  top: 1px;
  right: 1px;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: #16a34a;
  box-shadow: 0 0 0 2px var(--surface);
}

/* Mismo ancho de ficha que los iconos sueltos del menú: el texto queda alineado */
.menu-language {
  --size: 16px;
}

.menu-glyph {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 18px;
  height: 18px;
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
  padding: 16px 20px 0;
  overflow-y: auto;
}

/* ---------- Estado vacío ---------- */

.empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  max-width: 460px;
  margin: 48px auto 0;
  color: var(--text-muted);
  text-align: center;
}

.empty-icon {
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 14px;
  background: linear-gradient(135deg, #2b6cb0, #06b6d4);
  color: #fff;
  box-shadow: 0 12px 32px color-mix(in srgb, #2b6cb0 35%, transparent);
}

.empty h2 {
  margin: 14px 0 4px;
  color: var(--text);
  font-size: 1.1rem;
  font-weight: 650;
  letter-spacing: -0.015em;
}

.empty p {
  margin: 0 0 18px;
  line-height: 1.5;
}

.empty-options {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 10px;
  width: 100%;
}

.empty-option {
  display: flex;
  flex-direction: column;
  gap: 2px;
  align-items: flex-start;
  padding: 12px;
  border: 1px solid var(--border);
  border-radius: 10px;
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

.empty-option :deep(.language-icon) {
  margin-bottom: 6px;
}

.sidebar-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin: -4px 0 8px 6px;
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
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
