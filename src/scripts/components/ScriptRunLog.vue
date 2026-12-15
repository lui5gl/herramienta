<script setup lang="ts">
import { CircleCheck, CircleX, History, Square } from "@lucide/vue";
import { computed, type Component } from "vue";
import { formatDateTime, formatElapsed } from "../../shared/format";
import { ICON_STROKE, RUN_OUTCOME_LABELS } from "../constants";
import { runOutcome } from "../format";
import { RunOutcome, type ScriptRunRecord } from "../types/script";

const props = defineProps<{ records: ScriptRunRecord[] }>();

const BADGE_ICON_SIZE = 12;

// Solo los resultados que ocurrieron, para no mostrar contadores en cero.
const summary = computed(() =>
  Object.values(RunOutcome)
    .map((outcome) => ({
      outcome,
      count: props.records.filter((r) => runOutcome(r) === outcome).length,
    }))
    .filter((item) => item.count > 0),
);

const OUTCOME_ICONS: Record<RunOutcome, Component> = {
  [RunOutcome.Success]: CircleCheck,
  [RunOutcome.Failed]: CircleX,
  [RunOutcome.Stopped]: Square,
};
</script>

<template>
  <section class="runlog" aria-label="Bitácora de ejecuciones">
    <header class="head">
      <h3>Ejecuciones</h3>
      <span class="spacer" />
      <span
        v-for="item in summary"
        :key="item.outcome"
        class="badge"
        :class="`badge--${item.outcome}`"
        :title="RUN_OUTCOME_LABELS[item.outcome]"
      >
        <component
          :is="OUTCOME_ICONS[item.outcome]"
          :size="BADGE_ICON_SIZE"
          :stroke-width="ICON_STROKE"
        />
        {{ item.count }}
      </span>
    </header>
    <div v-if="records.length === 0" class="empty">
      <History :size="20" :stroke-width="ICON_STROKE" />
      <strong>Sin ejecuciones</strong>
      <span>Ejecuta el script para ver aquí cuándo corrió, cuánto tardó y si terminó bien.</span>
    </div>
    <div v-else class="table-wrap">
      <table>
        <thead>
          <tr>
            <th scope="col" class="col-date">Fecha</th>
            <th scope="col" class="col-result">Resultado</th>
            <th scope="col" class="col-duration">Duración</th>
            <th scope="col">Versión</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="record in records" :key="record.startedAt">
            <td>{{ formatDateTime(record.startedAt) }}</td>
            <td>
              <span class="badge" :class="`badge--${runOutcome(record)}`">
                <component
                  :is="OUTCOME_ICONS[runOutcome(record)]"
                  :size="BADGE_ICON_SIZE"
                  :stroke-width="ICON_STROKE"
                />
                {{ RUN_OUTCOME_LABELS[runOutcome(record)] }}
                <template v-if="runOutcome(record) === RunOutcome.Failed">
                  · {{ record.exitCode ?? "sin código" }}
                </template>
              </span>
            </td>
            <td>{{ formatElapsed(record.durationMs) }}</td>
            <td class="muted">v{{ record.revision }}</td>
          </tr>
        </tbody>
      </table>
    </div>
  </section>
</template>

<style scoped>
/* Ocupa el alto libre: la tarjeta llega al fondo en vez de dejar un vacío bajo la tabla */
.runlog {
  display: flex;
  flex: 1 0 auto;
  flex-direction: column;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: var(--surface);
}

.head {
  display: flex;
  gap: 6px;
  align-items: center;
  padding: 8px 12px;
  border-bottom: 1px solid var(--border);
}

.head h3 {
  margin: 0;
  font-size: 0.85rem;
  font-weight: 600;
}

.spacer {
  flex: 1;
}

.empty {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 4px;
  align-items: center;
  justify-content: center;
  padding: 32px 16px;
  color: var(--text-muted);
  text-align: center;
}

.empty strong {
  color: var(--text);
}

.table-wrap {
  max-height: 420px;
  overflow-y: auto;
}

/* Anchos fijos: las columnas quedan juntas en vez de repartirse por todo el ancho */
table {
  width: 100%;
  table-layout: fixed;
  border-collapse: collapse;
  font-size: 0.85rem;
  font-variant-numeric: tabular-nums;
}

th,
td {
  box-sizing: border-box;
  padding: 6px 10px;
  text-align: left;
  white-space: nowrap;
}

th {
  position: sticky;
  top: 0;
  background: var(--surface);
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

tbody tr + tr td {
  border-top: 1px solid var(--border);
}

tbody tr:hover td {
  background: var(--hover);
}

.col-date {
  width: 160px;
}

.col-result {
  width: 150px;
}

.col-duration {
  width: 100px;
}

.muted {
  color: var(--text-muted);
}

.badge {
  display: inline-flex;
  gap: 4px;
  align-items: center;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 0.78rem;
  font-weight: 600;
}

.badge--success {
  background: color-mix(in srgb, #16a34a 14%, transparent);
  color: #16a34a;
}

.badge--failed {
  background: color-mix(in srgb, var(--danger) 14%, transparent);
  color: var(--danger);
}

.badge--stopped {
  background: var(--hover);
  color: var(--text-muted);
}
</style>
