<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { CircleCheck, CircleX, Info, TriangleAlert } from "@lucide/vue";
import type { Component } from "vue";
import { ANALYZER_HINTS, ICON_SIZE, ICON_STROKE } from "../constants";
import {
  LintSeverity,
  type LintDiagnostic,
  type LintReport,
  type ScriptLanguage,
} from "../types/script";

defineProps<{ report: LintReport; language: ScriptLanguage }>();

const emit = defineEmits<{ select: [diagnostic: LintDiagnostic] }>();

const SEVERITY_ICONS: Record<LintSeverity, Component> = {
  [LintSeverity.Error]: CircleX,
  [LintSeverity.Warning]: TriangleAlert,
  [LintSeverity.Information]: Info,
};
</script>

<template>
  <section class="lint" aria-label="Revisión del script">
    <p v-if="report.diagnostics.length === 0" class="clean">
      <CircleCheck :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
      Sin problemas detectados
    </p>
    <ul v-else class="list">
      <li v-for="(d, i) in report.diagnostics" :key="i">
        <ark.button
          type="button"
          class="item"
          :class="`item--${d.severity}`"
          @click="emit('select', d)"
        >
          <component
            :is="SEVERITY_ICONS[d.severity]"
            class="icon"
            :size="ICON_SIZE"
            :stroke-width="ICON_STROKE"
          />
          <span class="where">{{ d.line }}:{{ d.column }}</span>
          <span class="message">{{ d.message }}</span>
          <span class="rule">{{ d.rule }}</span>
        </ark.button>
      </li>
    </ul>
    <p v-if="!report.analyzerAvailable" class="note">
      Solo se comprobó la sintaxis. Para más reglas instala
      {{ ANALYZER_HINTS[language].name }}:
      <code>{{ ANALYZER_HINTS[language].install }}</code>
    </p>
  </section>
</template>

<style scoped>
.lint {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 12px 14px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--surface);
  font-size: 0.85rem;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.lint:has(.clean) {
  border-color: color-mix(in srgb, #16a34a 35%, transparent);
  background: color-mix(in srgb, #16a34a 7%, var(--surface));
}

.clean {
  display: flex;
  gap: 8px;
  align-items: center;
  margin: 0;
  color: #16a34a;
  font-weight: 500;
}

.list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 160px;
  margin: 0;
  padding: 0;
  overflow-y: auto;
  list-style: none;
}

.item {
  display: flex;
  gap: 8px;
  align-items: baseline;
  width: 100%;
  padding: 6px 8px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.item:hover {
  background: var(--hover);
}

.icon {
  flex-shrink: 0;
  align-self: center;
}

.item--error .icon {
  color: var(--danger);
}

.item--warning .icon {
  color: #c19c00;
}

.item--information .icon {
  color: var(--accent);
}

.where {
  flex-shrink: 0;
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.78rem;
}

.message {
  flex: 1;
}

.rule {
  flex-shrink: 0;
  color: var(--text-muted);
  font-size: 0.75rem;
}

.note {
  margin: 0;
  color: var(--text-muted);
  font-size: 0.8rem;
}

.note code {
  font-family: "Geist Mono Variable", monospace;
  user-select: text;
}
</style>
