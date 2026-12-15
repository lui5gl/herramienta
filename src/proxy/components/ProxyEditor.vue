<script setup lang="ts">
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import { Save, Trash2 } from "@lucide/vue";
import { computed, ref } from "vue";
import NumberField from "../../macros/components/NumberField.vue";
import {
  BYPASS_ENTRY_MAX_CHARS,
  BYPASS_ENTRY_PATTERN,
  BYPASS_LOCAL,
  BYPASS_MAX_ENTRIES,
  BYPASS_SEPARATOR,
  DEFAULT_BYPASS,
  DEFAULT_PORT,
  HOST_PATTERN,
  ICON_SIZE,
  ICON_STROKE,
  PROXY_HOST_MAX_CHARS,
  PROXY_NAME_MAX_CHARS,
  PROXY_PORT_MAX,
  PROXY_PORT_MIN,
} from "../constants";
import type { ProxyDraft, ProxyProfile } from "../types/proxy";

/** `profile` es `null` al crear uno nuevo. */
const props = defineProps<{
  profile: ProxyProfile | null;
  active: boolean;
}>();

const emit = defineEmits<{
  save: [draft: ProxyDraft];
  remove: [];
  cancel: [];
}>();

interface FormState {
  name: string;
  host: string;
  port: number;
  /** Una excepción por línea tal cual se teclea. */
  bypass: string;
}

function toForm(profile: ProxyProfile | null): FormState {
  return {
    name: profile?.name ?? "",
    host: profile?.host ?? "",
    port: profile?.port ?? DEFAULT_PORT,
    bypass: (profile?.bypass ?? DEFAULT_BYPASS).join("\n"),
  };
}

// El panel crea un editor nuevo por perfil: el estado inicial no se recalcula.
const initial = JSON.stringify(toForm(props.profile));
const form = ref<FormState>(toForm(props.profile));
const deleteDialogOpen = ref(false);

const isNew = computed(() => props.profile === null);
const dirty = computed(() => JSON.stringify(form.value) !== initial);

const bypassEntries = computed(() =>
  form.value.bypass.split(BYPASS_SEPARATOR).filter((entry) => entry !== ""),
);

const nameValid = computed(() => {
  const length = form.value.name.trim().length;
  return length > 0 && length <= PROXY_NAME_MAX_CHARS;
});
const hostValid = computed(() => {
  const host = form.value.host.trim();
  return host.length > 0 && host.length <= PROXY_HOST_MAX_CHARS && HOST_PATTERN.test(host);
});
const bypassValid = computed(
  () =>
    bypassEntries.value.length <= BYPASS_MAX_ENTRIES &&
    bypassEntries.value.every(
      (entry) =>
        entry.length <= BYPASS_ENTRY_MAX_CHARS &&
        (entry === BYPASS_LOCAL || BYPASS_ENTRY_PATTERN.test(entry)),
    ),
);
const canSave = computed(
  () => dirty.value && nameValid.value && hostValid.value && bypassValid.value,
);

function submit(): void {
  if (!canSave.value) {
    return;
  }
  emit("save", {
    name: form.value.name.trim(),
    host: form.value.host.trim(),
    port: form.value.port,
    bypass: bypassEntries.value,
  });
}

function confirmRemove(): void {
  deleteDialogOpen.value = false;
  emit("remove");
}
</script>

<template>
  <form class="editor" @submit.prevent="submit">
    <div class="fields">
      <Field.Root class="field" :invalid="form.name !== '' && !nameValid">
        <Field.Label class="proxy-label">Nombre</Field.Label>
        <Field.Input
          v-model="form.name"
          class="proxy-input"
          placeholder="Oficina"
          :maxlength="PROXY_NAME_MAX_CHARS"
        />
      </Field.Root>

      <div class="row">
        <Field.Root class="field field--grow" :invalid="form.host !== '' && !hostValid">
          <Field.Label class="proxy-label">Servidor</Field.Label>
          <Field.Input
            v-model="form.host"
            class="proxy-input"
            placeholder="proxy.empresa.com"
            spellcheck="false"
            autocomplete="off"
            :maxlength="PROXY_HOST_MAX_CHARS"
          />
        </Field.Root>
        <div class="field field--port">
          <span class="proxy-label">Puerto</span>
          <NumberField
            v-model="form.port"
            label="Puerto"
            integer
            :min="PROXY_PORT_MIN"
            :max="PROXY_PORT_MAX"
          />
        </div>
      </div>
      <p v-if="form.host !== '' && !hostValid" class="proxy-hint proxy-hint--error">
        El servidor solo admite letras, números, «.» y «-».
      </p>

      <Field.Root class="field" :invalid="!bypassValid">
        <Field.Label class="proxy-label">Excepciones</Field.Label>
        <Field.Textarea
          v-model="form.bypass"
          class="proxy-input proxy-input--area"
          rows="3"
          spellcheck="false"
          placeholder="localhost&#10;*.intranet.local"
        />
        <Field.HelperText class="proxy-hint">
          Una por línea, sin proxy. «{{ BYPASS_LOCAL }}» exime la intranet.
        </Field.HelperText>
      </Field.Root>
      <p v-if="!bypassValid" class="proxy-hint proxy-hint--error">
        Hay excepciones no válidas o más de {{ BYPASS_MAX_ENTRIES }}.
      </p>

      <p class="proxy-hint">
        Se aplica al proxy de Windows y a HTTP_PROXY, HTTPS_PROXY y NO_PROXY (los programas ya
        abiertos no ven las variables).
      </p>
    </div>

    <footer class="actions">
      <Dialog.Root v-if="!isNew" v-model:open="deleteDialogOpen" role="alertdialog">
        <Dialog.Trigger
          type="button"
          class="proxy-btn proxy-btn--danger"
          :disabled="active"
          :title="active ? 'Desactiva el proxy antes de eliminarlo' : undefined"
        >
          <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Eliminar
        </Dialog.Trigger>
        <Teleport to="body">
          <Dialog.Backdrop class="proxy-dialog-backdrop" />
          <Dialog.Positioner class="proxy-dialog-positioner">
            <Dialog.Content class="proxy-dialog">
              <Dialog.Title class="proxy-dialog-title"
                >¿Eliminar «{{ profile?.name }}»?</Dialog.Title
              >
              <Dialog.Description class="proxy-dialog-desc">
                Se borrará este perfil. Esta acción no se puede deshacer.
              </Dialog.Description>
              <div class="proxy-dialog-actions">
                <Dialog.CloseTrigger type="button" class="proxy-btn">Cancelar</Dialog.CloseTrigger>
                <ark.button
                  type="button"
                  class="proxy-btn proxy-btn--danger-solid"
                  @click="confirmRemove"
                >
                  <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  Eliminar
                </ark.button>
              </div>
            </Dialog.Content>
          </Dialog.Positioner>
        </Teleport>
      </Dialog.Root>
      <span class="spacer" />
      <ark.button type="button" class="proxy-btn" @click="emit('cancel')">Cancelar</ark.button>
      <ark.button type="submit" class="proxy-btn proxy-btn--primary" :disabled="!canSave">
        <Save :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        {{ isNew ? "Crear" : "Guardar" }}
      </ark.button>
    </footer>
  </form>
</template>

<style scoped>
.editor {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
}

/* Solo los campos se desplazan; las acciones quedan fijas debajo */
.fields {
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

.fields > * {
  flex-shrink: 0;
}

.row {
  display: flex;
  gap: 10px;
}

.field {
  display: flex;
  flex-direction: column;
  gap: 5px;
}

.field--grow {
  flex: 1;
  min-width: 0;
}

.field--port {
  flex-shrink: 0;
}

.actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
  align-items: center;
  padding-top: 10px;
  border-top: 1px solid color-mix(in srgb, var(--text) 10%, transparent);
}

.spacer {
  flex: 1;
}
</style>
