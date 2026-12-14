<script setup lang="ts" generic="T extends string">
import { Select, createListCollection } from "@ark-ui/vue/select";
import { Check, ChevronDown } from "@lucide/vue";
import { computed } from "vue";

const props = defineProps<{
  label: string;
  options: readonly { value: T; label: string }[];
  disabled?: boolean;
}>();

const model = defineModel<T>({ required: true });

const ICON_SIZE = 14;

const collection = computed(() =>
  createListCollection({ items: [...props.options] }),
);

function onValueChange(details: { value: string[] }): void {
  const option = props.options.find((o) => o.value === details.value[0]);
  if (option) {
    model.value = option.value;
  }
}
</script>

<template>
  <Select.Root
    class="select"
    :collection="collection"
    :model-value="[model]"
    :disabled="disabled"
    :deselectable="false"
    @value-change="onValueChange"
  >
    <Select.Label class="visually-hidden">{{ label }}</Select.Label>
    <Select.Control>
      <Select.Trigger class="select-trigger">
        <Select.ValueText />
        <Select.Indicator class="select-indicator">
          <ChevronDown :size="ICON_SIZE" :stroke-width="2" />
        </Select.Indicator>
      </Select.Trigger>
    </Select.Control>
    <Teleport to="body">
      <Select.Positioner>
        <Select.Content class="popover">
          <Select.Item
            v-for="item in collection.items"
            :key="item.value"
            :item="item"
            class="popover-item"
          >
            <Select.ItemText>{{ item.label }}</Select.ItemText>
            <Select.ItemIndicator>
              <Check :size="ICON_SIZE" :stroke-width="2" />
            </Select.ItemIndicator>
          </Select.Item>
        </Select.Content>
      </Select.Positioner>
    </Teleport>
  </Select.Root>
</template>

<style scoped>
.select-trigger {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  padding: 3px 6px 3px 8px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--field);
  color: inherit;
  font: inherit;
  cursor: pointer;
}

.select-indicator {
  display: grid;
  color: var(--text-muted);
  transition: rotate 0.15s;
}

.select-indicator[data-state="open"] {
  rotate: 180deg;
}
</style>
