<script setup lang="ts">
import { Listbox, createListCollection } from "@ark-ui/vue/listbox";
import { AppWindow, Keyboard } from "@lucide/vue";
import { computed } from "vue";
import { ICON_STROKE } from "../constants";
import {
  formatDuration,
  hotkeyKeys,
  macroAccentVars,
  macroDurationMs,
  macroInitial,
} from "../format";
import type { Macro } from "../types/macro";

const props = defineProps<{
  macros: Macro[];
  playingId: number | null;
}>();

const selectedId = defineModel<number | null>("selectedId", { required: true });

const BADGE_ICON_SIZE = 12;

const collection = computed(() =>
  createListCollection({
    items: props.macros,
    itemToValue: (m) => String(m.id),
    itemToString: (m) => m.name,
  }),
);

function onValueChange(details: { value: string[] }): void {
  const macro = props.macros.find((m) => String(m.id) === details.value[0]);
  if (macro) {
    selectedId.value = macro.id;
  }
}
</script>

<template>
  <Listbox.Root
    :collection="collection"
    :model-value="selectedId === null ? [] : [String(selectedId)]"
    :deselectable="false"
    @value-change="onValueChange"
  >
    <Listbox.Label class="visually-hidden">Macros guardadas</Listbox.Label>
    <Listbox.Content class="list">
      <Listbox.Item
        v-for="item in collection.items"
        :key="item.id"
        :item="item"
        class="item"
        :style="macroAccentVars(item.id)"
      >
        <span class="avatar" aria-hidden="true">{{ macroInitial(item.name) }}</span>
        <span class="item-body">
        <Listbox.ItemText class="item-name">{{ item.name }}</Listbox.ItemText>
        <span class="item-meta">
          <span v-if="item.id === playingId" class="eq" aria-label="Reproduciendo"
            ><i /><i /><i
          /></span>
          {{ item.steps.length }} pasos ·
          {{ formatDuration(macroDurationMs(item.steps)) }}
        </span>
        <span v-if="item.hotkey || item.appTrigger" class="badges">
          <span v-if="item.hotkey" class="badge">
            <Keyboard :size="BADGE_ICON_SIZE" :stroke-width="ICON_STROKE" />
            {{ hotkeyKeys(item.hotkey).join("+") }}
          </span>
          <span v-if="item.appTrigger" class="badge">
            <AppWindow :size="BADGE_ICON_SIZE" :stroke-width="ICON_STROKE" />
            {{ item.appTrigger.exeName }}
          </span>
        </span>
        </span>
      </Listbox.Item>
    </Listbox.Content>
  </Listbox.Root>
</template>

<style scoped>
.list {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.item {
  position: relative;
  display: flex;
  gap: 12px;
  align-items: flex-start;
  padding: 10px;
  border: 1px solid transparent;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.12s ease;
}

.avatar {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 36px;
  height: 36px;
  border: 1px solid rgba(255, 255, 255, 0.3);
  border-radius: 10px;
  background: linear-gradient(135deg, var(--macro-a), var(--macro-b));
  color: #fff;
  font-size: 0.95rem;
  font-weight: 700;
  box-shadow:
    0 4px 10px color-mix(in srgb, var(--macro-b) 30%, transparent),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.item-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.list {
  outline: none;
}

.item:hover {
  background: var(--hover);
}

.item[data-state="checked"] {
  border-color: var(--border);
  background: var(--surface);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.06);
}

.item[data-state="checked"]::before {
  position: absolute;
  inset: 12px auto 12px -1px;
  width: 3px;
  border-radius: 0 3px 3px 0;
  background: linear-gradient(180deg, var(--macro-a), var(--macro-b));
  content: "";
}

.list:focus-visible .item[data-highlighted],
.item:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: -2px;
}

.item-name {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.item-meta {
  display: flex;
  gap: 6px;
  align-items: center;
  color: var(--text-muted);
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}

/* Ecualizador animado: la macro está sonando */
.eq {
  display: inline-flex;
  gap: 2px;
  align-items: flex-end;
  height: 10px;
}

.eq i {
  width: 2px;
  border-radius: 1px;
  background: #16a34a;
  animation: eq 0.9s ease-in-out infinite;
}

.eq i:nth-child(2) {
  animation-delay: -0.3s;
}

.eq i:nth-child(3) {
  animation-delay: -0.6s;
}

@keyframes eq {
  0%,
  100% {
    height: 3px;
  }
  50% {
    height: 10px;
  }
}

.badges {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.badge {
  display: inline-flex;
  gap: 4px;
  align-items: center;
  padding: 1px 6px;
  border-radius: 999px;
  background: var(--hover);
  color: var(--text-muted);
  font-size: 0.72rem;
}
</style>
