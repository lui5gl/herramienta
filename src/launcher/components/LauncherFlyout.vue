<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { createToaster } from "@ark-ui/vue/toast";
import { ChevronRight, PenLine, Workflow, Wrench } from "@lucide/vue";
import type { Component } from "vue";
import { STOP_SHORTCUT_KEYS, openMacros } from "../../macros";
import { PASSTHROUGH_SHORTCUT_KEYS, openPen } from "../../pen";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";

const toaster = createToaster({ placement: "bottom", gap: 8, offsets: "12px" });

interface Tool {
  id: string;
  name: string;
  description: string;
  icon: Component;
  metaLabel: string;
  shortcut: readonly string[];
  open: () => Promise<void>;
}

const tools: Tool[] = [
  {
    id: "pen",
    name: "Epic Pen",
    description: "Dibuja y resalta sobre la pantalla",
    icon: PenLine,
    metaLabel: "Modo trabajo",
    shortcut: PASSTHROUGH_SHORTCUT_KEYS,
    open: openPen,
  },
  {
    id: "macros",
    name: "Macros",
    description: "Graba y repite acciones de teclado y ratón",
    icon: Workflow,
    metaLabel: "Detener",
    shortcut: STOP_SHORTCUT_KEYS,
    open: openMacros,
  },
];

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
    <header class="header">
      <span class="header-icon"><Wrench :size="16" :stroke-width="2" /></span>
      <div>
        <h1>Herramientas</h1>
        <p class="subtitle">Utilidades rápidas para tu escritorio</p>
      </div>
    </header>

    <ul class="tools">
      <li v-for="tool in tools" :key="tool.id">
        <ark.button type="button" class="tool" @click="launch(tool)">
          <span class="tool-icon" :class="`tool-icon--${tool.id}`"
            ><component :is="tool.icon" :size="20" :stroke-width="2"
          /></span>
          <span class="tool-body">
            <span class="tool-name">{{ tool.name }}</span>
            <span class="tool-desc">{{ tool.description }}</span>
            <span class="tool-meta">
              {{ tool.metaLabel }}
              <kbd v-for="k in tool.shortcut" :key="k">{{ k }}</kbd>
            </span>
          </span>
          <ChevronRight class="tool-chevron" :size="16" :stroke-width="2" />
        </ark.button>
      </li>
    </ul>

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
</style>

<style scoped>
/* Manchas de color difusas bajo el cristal: dan profundidad aunque el escritorio sea plano */
.flyout {
  box-sizing: border-box;
  height: 100%;
  padding: 20px 16px;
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

/* Lista plana separada por divisores, sin cajas */
.tools {
  display: flex;
  flex-direction: column;
  margin: 0;
  padding: 0;
  list-style: none;
}

.tools li + li {
  border-top: 1px solid color-mix(in srgb, var(--text) 10%, transparent);
}

.tool {
  --tool-color: var(--accent);
  --tool-color-2: #c42b9c;
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  margin: 4px 0;
  padding: 10px;
  border: 0;
  border-radius: 10px;
  background: transparent;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition:
    background 0.18s ease,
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

.tool:hover {
  background: linear-gradient(
    90deg,
    color-mix(in srgb, var(--tool-color) 16%, transparent),
    transparent 85%
  );
  transform: translateX(2px);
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
  transform: translateX(2px) scale(0.99);
}

.tool:focus-visible {
  outline: 2px solid var(--tool-color);
  outline-offset: 2px;
}

.tool-icon {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 38px;
  height: 38px;
  border: 1px solid rgba(255, 255, 255, 0.35);
  border-radius: 11px;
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
