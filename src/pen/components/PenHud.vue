<script setup lang="ts">
import { ICON_STROKE } from "../constants";
import type { HudMessage } from "../types/pen";

defineProps<{
  message: HudMessage | null;
  /** Lado de la pantalla donde aparece: el opuesto a la barra para no taparla. */
  side: "top" | "bottom";
}>();
</script>

<template>
  <Transition name="hud">
    <div
      v-if="message"
      :key="message.id"
      class="hud"
      :class="`hud--${side}`"
      role="status"
      aria-live="polite"
    >
      <span
        v-if="message.swatch"
        class="hud-swatch"
        :style="{ background: message.swatch }"
      />
      <component
        :is="message.icon"
        v-else-if="message.icon"
        :size="20"
        :stroke-width="ICON_STROKE"
      />
      <span class="hud-label">{{ message.label }}</span>
      <span v-if="message.detail" class="hud-detail">{{ message.detail }}</span>
    </div>
  </Transition>
</template>

<style scoped>
.hud {
  position: absolute;
  left: 50%;
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 18px 10px 14px;
  border: 1px solid var(--glass-border);
  border-radius: 999px;
  background: var(--surface);
  backdrop-filter: var(--glass-blur);
  color: var(--text);
  font-size: 14px;
  font-weight: 500;
  pointer-events: none;
  translate: -50% 0;
  box-shadow:
    0 16px 48px rgba(0, 0, 0, 0.35),
    inset 0 1px 0 var(--glass-highlight);
}

.hud--bottom {
  bottom: 12%;
}

.hud--top {
  top: 12%;
}

.hud-swatch {
  width: 18px;
  height: 18px;
  border-radius: 50%;
  box-shadow:
    0 0 0 2px rgba(255, 255, 255, 0.85),
    0 0 14px var(--glass-highlight);
}

.hud-detail {
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 12px;
}

.hud-enter-active {
  transition:
    opacity 0.16s ease-out,
    transform 0.22s cubic-bezier(0.2, 1.4, 0.4, 1);
}

.hud-leave-active {
  transition:
    opacity 0.2s ease-in,
    transform 0.2s ease-in;
}

.hud-enter-from {
  opacity: 0;
  transform: scale(0.85);
}

.hud-leave-to {
  opacity: 0;
  transform: scale(0.95);
}
</style>
