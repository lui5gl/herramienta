<script setup lang="ts">
import powershellLogo from "devicon/icons/powershell/powershell-original.svg";
import pythonLogo from "devicon/icons/python/python-original.svg";
import { LANGUAGE_LABELS } from "../constants";
import { ScriptLanguage } from "../types/script";

defineProps<{ language: ScriptLanguage }>();

// SVG multicolor: el glifo de fuente de devicon es monocromo y en Python queda solo amarillo.
const LOGOS: Record<ScriptLanguage, string> = {
  [ScriptLanguage.Powershell]: powershellLogo,
  [ScriptLanguage.Python]: pythonLogo,
};
</script>

<template>
  <span class="language-icon" role="img" :aria-label="LANGUAGE_LABELS[language]" :title="LANGUAGE_LABELS[language]">
    <img class="logo" :src="LOGOS[language]" alt="" draggable="false" />
  </span>
</template>

<style scoped>
/* Tamaño único: el glifo es proporcional y quien lo usa solo cambia --size */
.language-icon {
  --size: 28px;
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: var(--size);
  height: var(--size);
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
}

/* Los logos son de marca (PowerShell es azul marino): sobre fondo oscuro necesitan una ficha clara */
@media (prefers-color-scheme: dark) {
  .language-icon {
    border-color: transparent;
    background: #e9edf5;
  }
}

.logo {
  width: calc(var(--size) * 0.62);
  height: calc(var(--size) * 0.62);
}
</style>
