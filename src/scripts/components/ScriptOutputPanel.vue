<script setup lang="ts">
import { LoaderCircle } from "@lucide/vue";
import { computed, nextTick, onUnmounted, ref, useTemplateRef, watch } from "vue";
import { formatElapsed, formatTime } from "../../shared/format";
import { ICON_SIZE, ICON_STROKE } from "../constants";
import { ANSI_COLORS, parseAnsi } from "../format";
import { OutputStream, RunState, type ScriptRun } from "../types/script";

const props = defineProps<{ run: ScriptRun }>();

/** Margen (px) para seguir considerando que el usuario está al final. */
const STICKY_THRESHOLD = 24;
const CLOCK_TICK_MS = 1000;

const terminal = useTemplateRef<HTMLPreElement>("terminal");
const followTail = ref(true);
const now = ref(Date.now());
let clock: number | undefined;

// Reloj solo mientras se ejecuta, para el tiempo transcurrido en vivo.
watch(
  () => props.run.state,
  (state) => {
    window.clearInterval(clock);
    clock = undefined;
    if (state === RunState.Running) {
      now.value = Date.now();
      clock = window.setInterval(() => (now.value = Date.now()), CLOCK_TICK_MS);
    }
  },
  { immediate: true },
);

onUnmounted(() => window.clearInterval(clock));

const elapsedMs = computed(() =>
  props.run.state === RunState.Running
    ? Math.max(0, now.value - props.run.startedAt)
    : props.run.durationMs,
);

const rendered = computed(() =>
  props.run.lines.map((line) => ({
    stderr: line.stream === OutputStream.Stderr,
    segments: parseAnsi(line.text),
  })),
);

function onScroll(): void {
  const el = terminal.value;
  if (el) {
    followTail.value =
      el.scrollHeight - el.scrollTop - el.clientHeight < STICKY_THRESHOLD;
  }
}

// Sigue la salida nueva salvo que el usuario haya subido para leer.
watch(
  () => props.run.lines.length,
  async () => {
    if (!followTail.value) {
      return;
    }
    await nextTick();
    if (terminal.value) {
      terminal.value.scrollTop = terminal.value.scrollHeight;
    }
  },
);
</script>

<template>
  <section class="output" aria-label="Salida del script">
    <header class="output-header">
      <span class="lights" aria-hidden="true"><i /><i /><i /></span>
      <h3>Salida</h3>
      <span v-if="run.state === RunState.Running" class="status status--running">
        <LoaderCircle class="spin" :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        En ejecución
      </span>
      <template v-else>
        <span v-if="run.killed" class="status status--error">Detenido</span>
        <span
          v-else
          class="status"
          :class="run.exitCode === 0 ? 'status--ok' : 'status--error'"
        >
          Código de salida {{ run.exitCode ?? "desconocido" }}
        </span>
      </template>
      <span class="status">Inicio {{ formatTime(run.startedAt) }}</span>
      <span v-if="run.state === RunState.Finished" class="status">
        Fin {{ formatTime(run.startedAt + run.durationMs) }}
      </span>
      <span class="status">
        {{ run.state === RunState.Running ? "Transcurrido" : "Duración" }}
        {{ formatElapsed(elapsedMs) }}
      </span>
      <span v-if="run.droppedLines > 0" class="status">
        {{ run.droppedLines }} líneas anteriores omitidas
      </span>
    </header>
    <pre
      ref="terminal"
      class="terminal"
      aria-live="polite"
      @scroll="onScroll"
    ><template v-if="rendered.length === 0"><span class="placeholder">{{ run.state === RunState.Running ? "Esperando salida…" : "El script no produjo salida." }}</span></template><div
      v-for="(line, i) in rendered"
      :key="i"
      :class="{ stderr: line.stderr }"
    ><span
      v-for="(segment, j) in line.segments"
      :key="j"
      :style="{
        color: segment.fg === null ? undefined : ANSI_COLORS[segment.fg],
        backgroundColor: segment.bg === null ? undefined : ANSI_COLORS[segment.bg],
      }"
    >{{ segment.text }}</span>{{ line.segments.length === 0 ? "\u200b" : "" }}</div></pre>
  </section>
</template>

<style scoped>
/* Consola siempre oscura con marco de ventana: la paleta ANSI está pensada para fondo negro */
.output {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 14px;
  background: #0c0c10;
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.22);
}

.output-header {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-items: center;
  padding: 9px 12px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  background: #17171d;
  color: #e6e6ea;
}

.lights {
  display: inline-flex;
  gap: 6px;
  margin-right: 4px;
}

.lights i {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: #ff5f57;
}

.lights i:nth-child(2) {
  background: #febc2e;
}

.lights i:nth-child(3) {
  background: #28c840;
}

.output-header h3 {
  margin: 0 6px 0 0;
  font-size: 0.85rem;
  font-weight: 600;
}

.status {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  height: 22px;
  padding: 0 8px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.06);
  color: rgba(230, 230, 234, 0.7);
  font-size: 0.74rem;
  font-variant-numeric: tabular-nums;
}

.status--running,
.status--ok {
  background: rgba(34, 197, 94, 0.15);
  color: #4ade80;
}

.status--error {
  background: rgba(244, 63, 94, 0.15);
  color: #fb7185;
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    rotate: 360deg;
  }
}

/* Crece con la salida entre un mínimo y un máximo; pasado el máximo se desplaza */
.terminal {
  min-height: 96px;
  max-height: 320px;
  margin: 0;
  padding: 12px 14px;
  overflow: auto;
  background: #0c0c10;
  color: #cccccc;
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.8rem;
  line-height: 1.45;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
}

.stderr {
  color: #e74856;
}

.placeholder {
  color: #767676;
}
</style>
