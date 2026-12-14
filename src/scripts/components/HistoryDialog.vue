<script setup lang="ts">
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Listbox, createListCollection } from "@ark-ui/vue/listbox";
import { History, RotateCcw } from "@lucide/vue";
import { computed, ref } from "vue";
import { formatDateTime } from "../../shared/format";
import { ICON_SIZE, ICON_STROKE } from "../constants";
import type { ScriptLanguage, ScriptVersion } from "../types/script";
import CodeEditor from "./CodeEditor.vue";

const props = defineProps<{
  language: ScriptLanguage;
  load: () => Promise<ScriptVersion[]>;
}>();

const emit = defineEmits<{ restore: [version: ScriptVersion] }>();

const open = ref(false);
const loading = ref(false);
const versions = ref<ScriptVersion[]>([]);
const selectedRevision = ref<number | null>(null);

const collection = computed(() =>
  createListCollection({
    items: versions.value,
    itemToValue: (v) => String(v.revision),
    itemToString: (v) => `v${v.revision}`,
  }),
);
const selected = computed(
  () => versions.value.find((v) => v.revision === selectedRevision.value) ?? null,
);

async function onOpenChange(details: { open: boolean }): Promise<void> {
  if (!details.open) {
    return;
  }
  loading.value = true;
  try {
    versions.value = await props.load();
    selectedRevision.value = versions.value[0]?.revision ?? null;
  } finally {
    loading.value = false;
  }
}

function onValueChange(details: { value: string[] }): void {
  const version = versions.value.find((v) => String(v.revision) === details.value[0]);
  if (version) {
    selectedRevision.value = version.revision;
  }
}

function restore(): void {
  if (selected.value) {
    emit("restore", selected.value);
    open.value = false;
  }
}
</script>

<template>
  <Dialog.Root v-model:open="open" @open-change="onOpenChange">
    <Dialog.Trigger type="button" class="secondary-button">
      <History :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
      Historial
    </Dialog.Trigger>
    <Teleport to="body">
      <Dialog.Backdrop class="dialog-backdrop" />
      <Dialog.Positioner class="dialog-positioner">
        <Dialog.Content class="dialog history">
          <Dialog.Title class="dialog-title">Historial de versiones</Dialog.Title>
          <Dialog.Description class="dialog-desc">
            Cada vez que guardas se archiva la versión anterior. Restaurar la
            carga en el editor; guarda para confirmarla.
          </Dialog.Description>
          <p v-if="loading" class="note">Cargando…</p>
          <p v-else-if="versions.length === 0" class="note">
            Aún no hay versiones anteriores.
          </p>
          <div v-else class="layout">
            <Listbox.Root
              :collection="collection"
              :model-value="selectedRevision === null ? [] : [String(selectedRevision)]"
              :deselectable="false"
              @value-change="onValueChange"
            >
              <Listbox.Label class="visually-hidden">Versiones</Listbox.Label>
              <Listbox.Content class="versions">
                <Listbox.Item
                  v-for="item in collection.items"
                  :key="item.revision"
                  :item="item"
                  class="version"
                >
                  <Listbox.ItemText class="version-name">v{{ item.revision }} · {{ item.name }}</Listbox.ItemText>
                  <span class="version-date">{{ formatDateTime(item.savedAt) }}</span>
                </Listbox.Item>
              </Listbox.Content>
            </Listbox.Root>
            <div v-if="selected" class="preview">
              <CodeEditor
                :key="selected.revision"
                :model-value="selected.content"
                :language="language"
                label="Contenido de la versión"
                readonly
              />
            </div>
          </div>
          <div class="dialog-actions">
            <Dialog.CloseTrigger type="button" class="ghost-button">Cerrar</Dialog.CloseTrigger>
            <ark.button type="button" class="primary-button" :disabled="!selected" @click="restore">
              <RotateCcw :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
              Restaurar
            </ark.button>
          </div>
        </Dialog.Content>
      </Dialog.Positioner>
    </Teleport>
  </Dialog.Root>
</template>

<style scoped>
.history {
  display: flex;
  flex-direction: column;
  width: min(920px, calc(100vw - 48px));
  height: min(640px, calc(100vh - 48px));
}

.note {
  flex: 1;
  margin: 0;
  color: var(--text-muted);
  font-size: 0.85rem;
}

.layout {
  display: grid;
  flex: 1;
  grid-template-columns: 240px 1fr;
  gap: 12px;
  min-height: 0;
  margin-bottom: 16px;
}

.versions {
  display: flex;
  flex-direction: column;
  gap: 2px;
  height: 100%;
  overflow-y: auto;
  outline: none;
}

.version {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 8px 10px;
  border: 1px solid transparent;
  border-radius: 8px;
  cursor: pointer;
}

.version:hover {
  background: var(--hover);
}

.version[data-state="checked"] {
  border-color: var(--border);
  background: var(--background);
}

.versions:focus-visible .version[data-highlighted] {
  outline: 2px solid var(--accent);
  outline-offset: -2px;
}

.version-name {
  overflow: hidden;
  font-size: 0.85rem;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.version-date {
  color: var(--text-muted);
  font-size: 0.75rem;
}

.preview {
  min-height: 0;
}
</style>
