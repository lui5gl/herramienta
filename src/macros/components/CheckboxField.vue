<script setup lang="ts">
import { Checkbox } from "@ark-ui/vue/checkbox";
import { Check } from "@lucide/vue";

defineProps<{ disabled?: boolean }>();

const checked = defineModel<boolean>({ required: true });

const INDICATOR_SIZE = 12;
</script>

<template>
  <Checkbox.Root
    class="checkbox"
    :checked="checked"
    :disabled="disabled"
    @update:checked="checked = $event === true"
  >
    <Checkbox.Control class="checkbox-control">
      <Checkbox.Indicator class="checkbox-indicator">
        <Check :size="INDICATOR_SIZE" :stroke-width="3" />
      </Checkbox.Indicator>
    </Checkbox.Control>
    <Checkbox.Label>
      <slot />
    </Checkbox.Label>
    <Checkbox.HiddenInput />
  </Checkbox.Root>
</template>

<style scoped>
.checkbox {
  display: inline-flex;
  gap: 6px;
  align-items: center;
  font-size: 0.85rem;
  cursor: pointer;
}

.checkbox[data-disabled] {
  cursor: not-allowed;
  opacity: 0.5;
}

.checkbox-control {
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  border: 1px solid var(--border);
  border-radius: 4px;
  background: var(--field);
}

.checkbox-control[data-state="checked"] {
  border-color: var(--accent-fill);
  background: var(--accent-fill);
  color: #fff;
}

.checkbox-control[data-focus-visible] {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.checkbox-indicator {
  display: grid;
}
</style>
