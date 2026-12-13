<script setup lang="ts">
import { Toast, Toaster, type CreateToasterReturn } from "@ark-ui/vue/toast";
import { CircleAlert, X } from "@lucide/vue";

defineProps<{ toaster: CreateToasterReturn }>();
</script>

<!-- Solo estructura y animación: cada ventana aplica su tema con :deep(.toast) -->
<template>
  <Toaster v-slot="toast" :toaster="toaster">
    <Toast.Root class="toast">
      <CircleAlert class="toast-icon" :size="16" :stroke-width="2" />
      <div class="toast-body">
        <Toast.Title class="toast-title">{{ toast.title }}</Toast.Title>
        <Toast.Description class="toast-desc">{{ toast.description }}</Toast.Description>
      </div>
      <Toast.CloseTrigger class="toast-close" aria-label="Cerrar aviso">
        <X :size="14" :stroke-width="2" />
      </Toast.CloseTrigger>
    </Toast.Root>
  </Toaster>
</template>

<style scoped>
.toast {
  display: flex;
  align-items: flex-start;
  padding: 10px 12px;
  /* Variables que Ark asigna en tiempo de ejecución para apilar y animar */
  translate: var(--x) var(--y);
  scale: var(--scale);
  z-index: var(--z-index);
  height: var(--height);
  opacity: var(--opacity);
  will-change: translate, opacity, scale;
  transition:
    translate 400ms,
    scale 400ms,
    opacity 400ms,
    height 400ms;
  transition-timing-function: cubic-bezier(0.21, 1.02, 0.73, 1);
}

.toast[data-state="closed"] {
  transition:
    translate 400ms,
    scale 400ms,
    opacity 200ms;
  transition-timing-function: cubic-bezier(0.06, 0.71, 0.55, 1);
}

.toast-icon {
  flex-shrink: 0;
  margin-top: 1px;
}

.toast-body {
  flex: 1;
  min-width: 0;
}

.toast-title {
  font-weight: 600;
}

.toast-desc {
  margin-top: 2px;
  overflow-wrap: anywhere;
}

.toast-close {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}
</style>
