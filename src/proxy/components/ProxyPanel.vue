<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { ArrowLeft, Plus } from "@lucide/vue";
import { computed, onBeforeUnmount, onMounted } from "vue";
import { ICON_SIZE, ICON_STROKE } from "../constants";
import { useProxies, type ErrorReporter } from "../composables/useProxies";
import "../styles/proxy.css";
import type { ProxyDraft } from "../types/proxy";
import ProxyEditor from "./ProxyEditor.vue";
import ProxyList from "./ProxyList.vue";

const props = defineProps<{ report: ErrorReporter }>();

const emit = defineEmits<{ back: [] }>();

const { profiles, status, selected, creating, editing, edit, startCreating, close, create, save, remove, activate } =
  useProxies((title, error) => props.report(title, error));

const title = computed(() => {
  if (creating.value) {
    return "Nuevo proxy";
  }
  return selected.value ? "Editar proxy" : "Proxy";
});

// Distingue un proxy puesto fuera de la app de la conexión directa.
const summary = computed(() => {
  if (!status.value.enabled) {
    return "Sin proxy";
  }
  const active = profiles.value.find((p) => p.id === status.value.activeId);
  return active ? `Activo: ${active.name}` : `Proxy externo · ${status.value.server ?? "desconocido"}`;
});

function goBack(): void {
  if (editing.value) {
    close();
  } else {
    emit("back");
  }
}

function onSave(draft: ProxyDraft): void {
  if (selected.value) {
    void save(selected.value.id, draft);
  }
}

// Esc retrocede un nivel: del editor a la lista y de la lista al panel de herramientas.
// No usar defaultPrevented: Ark lo marca en Esc aunque no haya nada que cerrar; el diálogo abierto se reconoce por el foco.
function onKeydown(event: KeyboardEvent): void {
  const inDialog = event.target instanceof Element && event.target.closest(".proxy-dialog") !== null;
  if (event.key === "Escape" && !inDialog) {
    goBack();
  }
}

onMounted(() => window.addEventListener("keydown", onKeydown));
onBeforeUnmount(() => window.removeEventListener("keydown", onKeydown));
</script>

<template>
  <section class="proxy">
    <header class="bar">
      <ark.button
        type="button"
        class="proxy-btn proxy-btn--icon"
        aria-label="Volver"
        title="Volver (Esc)"
        @click="goBack"
      >
        <ArrowLeft :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
      </ark.button>
      <div class="bar-text">
        <h2>{{ title }}</h2>
        <p v-if="!editing" class="proxy-hint bar-summary">{{ summary }}</p>
      </div>
      <ark.button v-if="!editing" type="button" class="proxy-btn proxy-btn--primary" @click="startCreating">
        <Plus :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Nuevo
      </ark.button>
    </header>

    <div class="body">
      <ProxyEditor v-if="creating" key="new" :profile="null" :active="false" @save="create" @cancel="close" />
      <ProxyEditor
        v-else-if="selected"
        :key="selected.id"
        :profile="selected"
        :active="selected.id === status.activeId"
        @save="onSave"
        @remove="remove(selected.id)"
        @cancel="close"
      />
      <template v-else>
        <ProxyList :profiles="profiles" :status="status" @edit="edit" @activate="activate" />
        <p v-if="profiles.length === 0" class="proxy-hint empty">
          Crea un proxy con «Nuevo» y cámbialo aquí o desde la bandeja.
        </p>
      </template>
    </div>
  </section>
</template>

<style scoped>
.proxy {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 14px;
  min-height: 0;
}

.bar {
  display: flex;
  gap: 8px;
  align-items: center;
}

.bar-text {
  flex: 1;
  min-width: 0;
}

.bar-text h2 {
  margin: 0;
  font-size: 1.05rem;
  font-weight: 600;
  letter-spacing: -0.01em;
}

.bar-summary {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.body {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
  /* Holgura = contorno de foco (2px + 2px de offset): el overflow lo recortaría */
  margin: -4px;
  padding: 4px;
  overflow-y: auto;
}

.body > * {
  flex-shrink: 0;
}

.empty {
  padding: 0 4px;
}
</style>
