<script setup lang="ts">
import { Combobox, useListCollection } from "@ark-ui/vue/combobox";
import { useFilter } from "@ark-ui/vue/locale";
import { Check, ChevronDown } from "@lucide/vue";
import { KEY_CATALOG, type KeyDefinition } from "./keyNames";

const props = withDefaults(
  defineProps<{
    label: string;
    placeholder?: string;
    disabled?: boolean;
    /** Vacía el campo tras elegir: para añadir teclas una a una. */
    clearOnSelect?: boolean;
  }>(),
  { placeholder: "Buscar tecla…", disabled: false, clearOnSelect: false },
);

/** KeyboardEvent.code de la tecla elegida; null si no hay ninguna del catálogo. */
const model = defineModel<string | null>({ required: true });

const ICON_SIZE = 14;

const filters = useFilter({ sensitivity: "base" });
const { collection, filter } = useListCollection<KeyDefinition>({
  initialItems: [...KEY_CATALOG],
  itemToValue: (k) => k.code,
  itemToString: (k) => k.label,
  groupBy: (k) => k.group,
  filter: filters.value.contains,
});

function onValueChange(details: { value: string[] }): void {
  const code = details.value[0];
  if (code !== undefined) {
    model.value = code;
  }
}

// Solo filtra lo tecleado: al elegir, el texto pasa a ser la etiqueta y no debe acotar la lista.
function onInputValueChange(details: Combobox.InputValueChangeDetails): void {
  if (details.reason === "input-change") {
    filter(details.inputValue);
  }
}

function onOpenChange(details: { open: boolean }): void {
  if (details.open) {
    filter("");
  }
}
</script>

<template>
  <Combobox.Root
    class="key-picker"
    :collection="collection"
    :model-value="model === null ? [] : [model]"
    :disabled="disabled"
    :selection-behavior="props.clearOnSelect ? 'clear' : 'replace'"
    :positioning="{ sameWidth: false }"
    open-on-click
    @value-change="onValueChange"
    @input-value-change="onInputValueChange"
    @open-change="onOpenChange"
  >
    <Combobox.Label class="visually-hidden">{{ label }}</Combobox.Label>
    <Combobox.Control class="key-picker-control">
      <Combobox.Input class="key-picker-input" :placeholder="placeholder" />
      <Combobox.Trigger class="key-picker-trigger">
        <ChevronDown :size="ICON_SIZE" :stroke-width="2" />
      </Combobox.Trigger>
    </Combobox.Control>
    <Teleport to="body">
      <Combobox.Positioner>
        <Combobox.Content class="popover">
          <Combobox.Empty class="popover-empty"
            >Sin coincidencias</Combobox.Empty
          >
          <Combobox.ItemGroup
            v-for="[group, keys] in collection.group()"
            :key="group"
          >
            <Combobox.ItemGroupLabel class="popover-group-label">{{
              group
            }}</Combobox.ItemGroupLabel>
            <Combobox.Item
              v-for="item in keys"
              :key="item.code"
              :item="item"
              class="popover-item"
            >
              <Combobox.ItemText>{{ item.label }}</Combobox.ItemText>
              <Combobox.ItemIndicator>
                <Check :size="ICON_SIZE" :stroke-width="2" />
              </Combobox.ItemIndicator>
            </Combobox.Item>
          </Combobox.ItemGroup>
        </Combobox.Content>
      </Combobox.Positioner>
    </Teleport>
  </Combobox.Root>
</template>

<style scoped>
.key-picker-control {
  position: relative;
  display: flex;
}

.key-picker-input {
  box-sizing: border-box;
  width: 130px;
  padding: 3px 24px 3px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
}

.key-picker-input[data-disabled] {
  cursor: not-allowed;
  opacity: 0.5;
}

.key-picker-trigger {
  position: absolute;
  top: 50%;
  right: 4px;
  display: grid;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--text-muted);
  cursor: pointer;
  translate: 0 -50%;
}
</style>
