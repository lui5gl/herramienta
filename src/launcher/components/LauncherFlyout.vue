<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { createToaster } from "@ark-ui/vue/toast";
import { ChevronRight, PenLine, Wrench } from "@lucide/vue";
import ErrorToaster from "../../shared/components/ErrorToaster.vue";
import { PASSTHROUGH_SHORTCUT_KEYS, openPen } from "../../pen";

const toaster = createToaster({ placement: "bottom", gap: 8, offsets: "12px" });

async function launchPen(): Promise<void> {
  try {
    await openPen();
  } catch (e) {
    toaster.error({ title: "No se pudo abrir Epic Pen", description: String(e) });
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

    <h2 class="section">Dibujo</h2>
    <ul class="tools">
      <li>
        <ark.button type="button" class="tool" @click="launchPen">
          <span class="tool-icon tool-icon--pen"><PenLine :size="20" :stroke-width="2" /></span>
          <span class="tool-body">
            <span class="tool-name">Epic Pen</span>
            <span class="tool-desc">Dibuja y resalta sobre la pantalla</span>
            <span class="tool-meta">
              Modo trabajo <kbd v-for="k in PASSTHROUGH_SHORTCUT_KEYS" :key="k">{{ k }}</kbd>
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
  width: 32px;
  height: 32px;
  border: 1px solid var(--glass-border);
  border-radius: 10px;
  background: linear-gradient(135deg, var(--accent), color-mix(in srgb, var(--accent) 55%, #c42b9c));
  color: #fff;
  box-shadow:
    0 4px 14px color-mix(in srgb, var(--accent) 35%, transparent),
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

.tools {
  display: grid;
  gap: 6px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.tool {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 12px;
  border: 1px solid var(--glass-border);
  border-radius: 14px;
  background: var(--glass);
  backdrop-filter: var(--glass-blur);
  box-shadow:
    0 8px 28px var(--glass-shadow),
    inset 0 1px 0 var(--glass-highlight);
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
  transition:
    background-color 0.15s ease,
    box-shadow 0.15s ease,
    transform 0.08s ease;
}

.tool:hover {
  background: var(--glass-hover);
  box-shadow:
    0 10px 32px var(--glass-shadow),
    inset 0 1px 0 var(--glass-highlight);
}

.tool:active {
  transform: scale(0.99);
}

.tool:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.tool-icon {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 40px;
  height: 40px;
  border-radius: 10px;
  color: #fff;
}

.tool-icon--pen {
  background: linear-gradient(135deg, #ff5f6d, #c42b9c);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25);
}

.tool-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.tool-name {
  font-weight: 600;
}

.tool-desc {
  color: var(--text-muted);
  font-size: 0.85rem;
}

.tool-meta {
  display: flex;
  align-items: center;
  gap: 3px;
  margin-top: 4px;
  color: var(--text-muted);
  font-size: 0.75rem;
}

kbd {
  padding: 0 5px;
  border: 1px solid var(--glass-border);
  border-bottom-width: 2px;
  border-radius: 4px;
  background: var(--glass);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.7rem;
}

.tool-chevron {
  flex-shrink: 0;
  color: var(--text-muted);
  transition: transform 0.12s ease;
}

.tool:hover .tool-chevron {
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
