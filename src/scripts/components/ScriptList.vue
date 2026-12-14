<script setup lang="ts">
import { Listbox, createListCollection } from "@ark-ui/vue/listbox";
import { LoaderCircle, Search } from "@lucide/vue";
import { computed, ref } from "vue";
import {
  ICON_STROKE,
  LANGUAGE_INITIALS,
  LANGUAGE_LABELS,
  LANGUAGE_ORDER,
} from "../constants";
import type { Script } from "../types/script";

const props = defineProps<{
  scripts: Script[];
  runningIds: ReadonlySet<number>;
}>();

const selectedId = defineModel<number | null>("selectedId", { required: true });

const BADGE_ICON_SIZE = 12;
const SEARCH_ICON_SIZE = 14;

const query = ref("");

// Busca en nombre y código; ordena por lenguaje (para agrupar) y luego por nombre.
const collection = computed(() => {
  const needle = query.value.trim().toLowerCase();
  const items = props.scripts
    .filter(
      (s) =>
        needle === "" ||
        s.name.toLowerCase().includes(needle) ||
        s.content.toLowerCase().includes(needle),
    )
    .sort(
      (a, b) =>
        LANGUAGE_ORDER.indexOf(a.language) - LANGUAGE_ORDER.indexOf(b.language) ||
        a.name.localeCompare(b.name),
    );
  return createListCollection({
    items,
    itemToValue: (s) => String(s.id),
    itemToString: (s) => s.name,
    groupBy: (s) => s.language,
  });
});

function lineCount(content: string): number {
  return content === "" ? 0 : content.split("\n").length;
}

function onValueChange(details: { value: string[] }): void {
  const script = props.scripts.find((s) => String(s.id) === details.value[0]);
  if (script) {
    selectedId.value = script.id;
  }
}
</script>

<template>
  <Listbox.Root
    class="root"
    :collection="collection"
    :model-value="selectedId === null ? [] : [String(selectedId)]"
    :deselectable="false"
    @value-change="onValueChange"
  >
    <Listbox.Label class="visually-hidden">Scripts guardados</Listbox.Label>
    <label class="search">
      <Search :size="SEARCH_ICON_SIZE" :stroke-width="ICON_STROKE" />
      <span class="visually-hidden">Buscar scripts</span>
      <Listbox.Input
        v-model="query"
        class="search-input"
        type="search"
        placeholder="Buscar por nombre o código"
      />
    </label>
    <Listbox.Content class="list">
      <Listbox.ItemGroup
        v-for="[language, items] in collection.group()"
        :key="language"
        class="group"
      >
        <Listbox.ItemGroupLabel class="group-label">
          {{ LANGUAGE_LABELS[items[0].language] }} · {{ items.length }}
        </Listbox.ItemGroupLabel>
        <Listbox.Item
          v-for="item in items"
          :key="item.id"
          :item="item"
          class="item"
        >
          <span class="lang-avatar" :class="`lang-avatar--${item.language}`">{{
            LANGUAGE_INITIALS[item.language]
          }}</span>
          <span class="item-body">
            <Listbox.ItemText class="item-name">{{ item.name }}</Listbox.ItemText>
            <span class="item-meta">
              <LoaderCircle
                v-if="runningIds.has(item.id)"
                class="running"
                :size="BADGE_ICON_SIZE"
                :stroke-width="ICON_STROKE"
              />
              v{{ item.revision }} · {{ lineCount(item.content) }} líneas
            </span>
          </span>
        </Listbox.Item>
      </Listbox.ItemGroup>
      <Listbox.Empty class="empty">Ningún script coincide</Listbox.Empty>
    </Listbox.Content>
  </Listbox.Root>
</template>

<style scoped>
.root {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.search {
  display: flex;
  gap: 8px;
  align-items: center;
  height: 36px;
  padding: 0 10px;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: var(--field);
  color: var(--text-muted);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.search:focus-within {
  outline: 2px solid var(--accent);
  outline-offset: -1px;
}

.search-input {
  flex: 1;
  min-width: 0;
  padding: 6px 0;
  border: none;
  background: transparent;
  color: var(--text);
  font: inherit;
  font-size: 0.85rem;
  outline: none;
}

.list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  outline: none;
}

.group {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.group-label {
  padding: 4px 6px 2px;
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

.item {
  position: relative;
  display: flex;
  gap: 12px;
  align-items: center;
  padding: 9px 10px;
  border: 1px solid transparent;
  border-radius: 12px;
  cursor: pointer;
  transition: background 0.12s ease;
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
  background: var(--accent);
  content: "";
}

.item-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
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

.running {
  flex-shrink: 0;
  color: #16a34a;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    rotate: 360deg;
  }
}

.item-meta {
  display: flex;
  gap: 5px;
  align-items: center;
  color: var(--text-muted);
  font-size: 0.78rem;
  font-variant-numeric: tabular-nums;
}

.empty {
  padding: 8px;
  color: var(--text-muted);
  font-size: 0.85rem;
}
</style>
