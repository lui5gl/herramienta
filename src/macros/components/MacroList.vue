<script setup lang="ts">
import { Listbox, createListCollection } from "@ark-ui/vue/listbox";
import { AppWindow, Keyboard, Play } from "@lucide/vue";
import { computed } from "vue";
import { ICON_STROKE } from "../constants";
import { formatDuration, hotkeyKeys, macroDurationMs } from "../format";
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
      >
        <Listbox.ItemText class="item-name">
          <Play
            v-if="item.id === playingId"
            class="playing"
            :size="BADGE_ICON_SIZE"
            :stroke-width="ICON_STROKE"
          />
          {{ item.name }}
        </Listbox.ItemText>
        <span class="item-meta"
          >{{ item.steps.length }} pasos ·
          {{ formatDuration(macroDurationMs(item.steps)) }}</span
        >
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
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 10px 12px;
  border: 1px solid transparent;
  border-radius: 10px;
  cursor: pointer;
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
}

.list:focus-visible .item[data-highlighted],
.item:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: -2px;
}

.item-name {
  display: flex;
  gap: 6px;
  align-items: center;
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.playing {
  flex-shrink: 0;
  color: #16a34a;
}

.item-meta {
  color: var(--text-muted);
  font-size: 0.78rem;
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
