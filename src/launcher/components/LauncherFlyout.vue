<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { createToaster } from "@ark-ui/vue/toast";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { ChevronRight, Globe, Minus, PenLine, SquareTerminal, Workflow, Wrench } from "@lucide/vue";
import { onBeforeUnmount, onMounted, ref, type Component } from "vue";
import { STOP_SHORTCUT_KEYS, openMacros } from "../../macros";
import { PASSTHROUGH_SHORTCUT_KEYS, openPen } from "../../pen";
import ProxyPanel from "../../proxy/components/ProxyPanel.vue";
import { openScripts } from "../../scripts";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";

const toaster = createToaster({ placement: "bottom", gap: 8, offsets: "12px" });

/** Vista activa dentro de la propia ventana del launcher. */
const view = ref<"tools" | "proxy">("tools");

function reportError(title: string, error: unknown): void {
  toaster.error({ title, description: String(error) });
}

interface Tool {
  id: string;
  name: string;
  description: string;
  icon: Component;
  /** Atajo global destacado; `null` si la herramienta no tiene. */
  shortcut: { label: string; keys: readonly string[] } | null;
  open: () => void | Promise<void>;
}

const tools: Tool[] = [
  {
    id: "pen",
    name: "Epic Pen",
    description: "Dibuja y resalta sobre la pantalla",
    icon: PenLine,
    shortcut: { label: "Modo trabajo", keys: PASSTHROUGH_SHORTCUT_KEYS },
    open: openPen,
  },
  {
    id: "macros",
    name: "Macros",
    description: "Graba y repite acciones de teclado y ratón",
    icon: Workflow,
    shortcut: { label: "Detener", keys: STOP_SHORTCUT_KEYS },
    open: openMacros,
  },
  {
    id: "scripts",
    name: "Scripts",
    description: "Guarda y ejecuta scripts de PowerShell y Python",
    icon: SquareTerminal,
    shortcut: null,
    open: openScripts,
  },
  {
    id: "proxy",
    name: "Proxy",
    description: "Cambia entre proxies o conéctate sin ninguno",
    icon: Globe,
    shortcut: null,
    open: () => {
      view.value = "proxy";
    },
  },
];

// La ventana no sale en la barra de tareas: ocultarla equivale a minimizarla a la bandeja.
async function hideLauncher(): Promise<void> {
  try {
    await getCurrentWindow().hide();
  } catch (e) {
    toaster.error({ title: "No se pudo ocultar el panel", description: String(e) });
  }
}

function onKeydown(event: KeyboardEvent): void {
  // En el panel de proxy, Esc lo gestiona el propio panel (retrocede un nivel).
  if (event.key === "Escape" && view.value === "tools") void hideLauncher();
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));

async function launch(tool: Tool): Promise<void> {
  try {
    await tool.open();
  } catch (e) {
    toaster.error({
      title: `No se pudo abrir ${tool.name}`,
      description: String(e),
    });
  }
}
</script>

<template>
  <main class="flyout">
    <header v-if="view === 'tools'" class="header">
      <span class="header-icon"><Wrench :size="16" :stroke-width="2" /></span>
      <div class="header-text">
        <h1>Taller</h1>
        <p class="subtitle">Dibuja, automatiza y ejecuta en tu escritorio</p>
      </div>
      <ark.button
        type="button"
        class="header-action"
        title="Ocultar en la bandeja (Esc)"
        aria-label="Ocultar en la bandeja"
        @click="hideLauncher"
      >
        <Minus :size="16" :stroke-width="2" />
      </ark.button>
    </header>

    <ul v-if="view === 'tools'" class="tools">
      <li v-for="tool in tools" :key="tool.id">
        <ark.button type="button" class="tool" @click="launch(tool)">
          <span class="tool-icon" :class="`tool-icon--${tool.id}`"
            ><component :is="tool.icon" :size="20" :stroke-width="2"
          /></span>
          <span class="tool-body">
            <span class="tool-name">{{ tool.name }}</span>
            <span class="tool-desc">{{ tool.description }}</span>
            <span v-if="tool.shortcut" class="tool-meta">
              {{ tool.shortcut.label }}
              <kbd v-for="k in tool.shortcut.keys" :key="k">{{ k }}</kbd>
            </span>
          </span>
          <ChevronRight class="tool-chevron" :size="16" :stroke-width="2" />
        </ark.button>
      </li>
    </ul>

    <ProxyPanel v-if="view === 'proxy'" :report="reportError" @back="view = 'tools'" />

    <footer v-if="view === 'tools'" class="footer">
      <span class="footer-hint"
        ><kbd>Esc</kbd> oculta el panel · vuelve desde la bandeja</span
      >
    </footer>

    <ErrorToaster :toaster="toaster" />
  </main>
</template>

<style>
/* La ventana es transparente con efecto acrylic: el escritorio difuminado hace de fondo */
:root {
  --tint: rgba(243, 243, 247, 0.55);
  --glass: rgba(255, 255, 255, 0.42);
  --glass-hover: rgba(255, 255, 255, 0.6);
  --glass-border: rgba(255, 255, 255, 0.65);
  --glass-highlight: rgba(255, 255, 255, 0.8);
  --glass-shadow: rgba(31, 38, 80, 0.14);
  --glass-blur: blur(18px) saturate(180%);
  --text: #16161a;
  --text-muted: rgba(22, 22, 26, 0.62);
  --accent: #005fb8;
  --aurora-1: rgba(255, 95, 109, 0.28);
  --aurora-2: rgba(76, 140, 255, 0.28);
  --aurora-3: rgba(196, 43, 156, 0.2);
  font-family: "Geist Variable", "Segoe UI", sans-serif;
  font-size: 14px;
  color: var(--text);
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

@media (prefers-color-scheme: dark) {
  :root {
    --tint: rgba(24, 24, 30, 0.5);
    --glass: rgba(255, 255, 255, 0.07);
    --glass-hover: rgba(255, 255, 255, 0.12);
    --glass-border: rgba(255, 255, 255, 0.12);
    --glass-highlight: rgba(255, 255, 255, 0.14);
    --glass-shadow: rgba(0, 0, 0, 0.35);
    --text: #f5f5f7;
    --text-muted: rgba(245, 245, 247, 0.62);
    --accent: #4cc2ff;
    --aurora-1: rgba(255, 95, 109, 0.22);
    --aurora-2: rgba(76, 140, 255, 0.24);
    --aurora-3: rgba(196, 43, 156, 0.18);
  }
}

html,
body,
#app {
  margin: 0;
  height: 100%;
  overflow: hidden;
  background: transparent;
  user-select: none;
}

/* Ark oculta las partes cerradas con [hidden]; un `display` propio no debe anularlo */
[hidden] {
  display: none !important;
}

.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
</style>

<style scoped>
/* Manchas de color difusas bajo el cristal: dan profundidad aunque el escritorio sea plano */
.flyout {
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  height: 100%;
  padding: 20px 16px 14px;
  background:
    radial-gradient(circle at 12% 8%, var(--aurora-1), transparent 45%),
    radial-gradient(circle at 92% 38%, var(--aurora-2), transparent 50%),
    radial-gradient(circle at 30% 100%, var(--aurora-3), transparent 45%),
    var(--tint);
}

.header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 20px;
}

.header-icon {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 11px;
  /* Mezcla los colores de las herramientas (pen + macros) */
  background: linear-gradient(135deg, #ff5f6d, #8b5cf6 55%, #4c8cff);
  color: #fff;
  box-shadow:
    0 4px 12px color-mix(in srgb, #8b5cf6 35%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.header-text {
  flex: 1;
  min-width: 0;
}

.header-action {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  align-self: flex-start;
  width: 28px;
  height: 28px;
  padding: 0;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  transition:
    background 0.15s ease,
    color 0.15s ease;
}

.header-action:hover {
  background: var(--glass-hover);
  color: var(--text);
}

.header-action:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

h1 {
  margin: 0;
  font-family: inherit;
  font-size: 1.15rem;
  font-weight: 600;
  letter-spacing: -0.01em;
}

.subtitle {
  margin: 1px 0 0;
  color: var(--text-muted);
  font-size: 0.85rem;
}

.section {
  margin: 0 0 8px 2px;
  color: var(--text-muted);
  font-size: 0.78rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

/* Tarjetas de cristal: el color de cada herramienta brilla al pasar el ratón */
.tools {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.footer {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 10px 4px 0;
  border-top: 1px solid color-mix(in srgb, var(--text) 10%, transparent);
  color: var(--text-muted);
  font-size: 0.75rem;
}

.footer-hint {
  display: inline-flex;
  gap: 6px;
  align-items: center;
}

.tool {
  --tool-color: var(--accent);
  --tool-color-2: #c42b9c;
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 12px;
  overflow: hidden;
  border: 1px solid var(--glass-border);
  border-radius: 14px;
  background: var(--glass);
  color: inherit;
  font: inherit;
  text-align: left;
  box-shadow:
    0 2px 8px var(--glass-shadow),
    inset 0 1px 0 var(--glass-highlight);
  cursor: pointer;
  transition:
    background 0.18s ease,
    border-color 0.18s ease,
    box-shadow 0.18s ease,
    transform 0.18s ease;
}

/* Barra de color lateral: aparece al pasar el ratón */
.tool::before {
  position: absolute;
  inset: 10px auto 10px 0;
  width: 3px;
  border-radius: 0 3px 3px 0;
  background: linear-gradient(180deg, var(--tool-color), var(--tool-color-2));
  content: "";
  transform: scaleY(0);
  transition: transform 0.2s ease;
}

.tool:has(.tool-icon--pen) {
  --tool-color: #ff5f6d;
  --tool-color-2: #ffb547;
}

.tool:has(.tool-icon--macros) {
  --tool-color: #4c8cff;
  --tool-color-2: #8b5cf6;
}

.tool:has(.tool-icon--scripts) {
  --tool-color: #2b6cb0;
  --tool-color-2: #06b6d4;
}

.tool:has(.tool-icon--proxy) {
  --tool-color: #0d9488;
  --tool-color-2: #2b6cb0;
}

.tool:hover {
  border-color: color-mix(in srgb, var(--tool-color) 45%, var(--glass-border));
  background:
    linear-gradient(
      100deg,
      color-mix(in srgb, var(--tool-color) 20%, transparent),
      transparent 75%
    ),
    var(--glass-hover);
  box-shadow:
    0 10px 24px color-mix(in srgb, var(--tool-color) 25%, transparent),
    inset 0 1px 0 var(--glass-highlight);
  transform: translateY(-2px);
}

.tool:hover::before,
.tool:focus-visible::before {
  transform: scaleY(1);
}

.tool .tool-icon {
  transition: transform 0.2s ease;
}

.tool:hover .tool-icon {
  transform: scale(1.08) rotate(-4deg);
}

.tool:active {
  transform: translateY(0) scale(0.985);
}

.tool:focus-visible {
  outline: 2px solid var(--tool-color);
  outline-offset: 2px;
}

.tool-icon {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 42px;
  height: 42px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 12px;
  background: linear-gradient(135deg, var(--tool-color), var(--tool-color-2));
  color: #fff;
  box-shadow:
    0 4px 12px color-mix(in srgb, var(--tool-color) 40%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.35);
}

.tools + .section {
  margin-top: 18px;
}

.tool-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.tool-name {
  font-weight: 500;
  letter-spacing: -0.01em;
}

.tool-desc {
  color: var(--text-muted);
  font-size: 0.82rem;
}

.tool-meta {
  display: flex;
  align-items: center;
  gap: 4px;
  margin-top: 4px;
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.72rem;
}

kbd {
  padding: 0 4px;
  border: 1px solid color-mix(in srgb, var(--text) 14%, transparent);
  border-radius: 4px;
  background: transparent;
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.68rem;
}

.tool-chevron {
  flex-shrink: 0;
  color: var(--text-muted);
  opacity: 0;
  transition:
    opacity 0.12s ease,
    transform 0.12s ease;
}

.tool:hover .tool-chevron,
.tool:focus-visible .tool-chevron {
  opacity: 1;
  transform: translateX(2px);
}

/* ---------- Tema del aviso de error ---------- */

.flyout :deep(.toast) {
  box-sizing: border-box;
  gap: 8px;
  width: calc(100vw - 24px);
  border: 1px solid rgba(232, 17, 35, 0.35);
  border-radius: 12px;
  background: color-mix(in srgb, #e81123 12%, var(--glass));
  backdrop-filter: var(--glass-blur);
  color: #e81123;
  font-size: 0.85rem;
  box-shadow:
    0 8px 28px var(--glass-shadow),
    inset 0 1px 0 var(--glass-highlight);
}

.flyout :deep(.toast-desc),
.flyout :deep(.toast-close) {
  color: var(--text-muted);
}

.flyout :deep(.toast-close:hover) {
  background: var(--glass-hover);
}
</style>
