<script setup lang="ts">
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import { Download } from "@lucide/vue";
import { computed, ref } from "vue";
import { ImportStatus, type ImportPreviewView } from "../types/share";

const props = defineProps<{
  /** Qué se importa, en minúscula y con artículo indeterminado («un script»). */
  subject: string;
  preview: (code: string) => Promise<ImportPreviewView>;
  apply: (code: string) => Promise<void>;
  /** La copia local sustituida se conserva en el historial. */
  keepsHistory?: boolean;
}>();

const ICON_SIZE = 16;
const ICON_STROKE = 2;

const ACTION_LABELS: Record<ImportStatus, string> = {
  [ImportStatus.New]: "Importar",
  [ImportStatus.Update]: "Actualizar",
  [ImportStatus.Same]: "Importar",
  [ImportStatus.Diverged]: "Sobrescribir",
};

const open = ref(false);
const code = ref("");
const result = ref<ImportPreviewView | null>(null);
const error = ref<string | null>(null);
const importing = ref(false);
/** Descarta respuestas de comprobaciones anteriores si el usuario sigue escribiendo. */
let requestId = 0;

const statusMessage = computed(() => {
  const preview = result.value;
  if (!preview) {
    return "";
  }
  const local = preview.local ? `v${preview.local.revision}` : "";
  switch (preview.status) {
    case ImportStatus.New:
      return `Se añadirá como nuevo (v${preview.revision}).`;
    case ImportStatus.Update:
      return `Hay una versión más reciente: v${preview.revision} (tienes ${local}).`;
    case ImportStatus.Same:
      return `Ya tienes esta versión (${local}).`;
    case ImportStatus.Diverged:
      return `Tu copia (${local}) es más reciente o tiene cambios propios; importar la sustituirá${
        props.keepsHistory ? " (quedará en el historial)" : ""
      }.`;
  }
});

async function check(): Promise<void> {
  const current = ++requestId;
  result.value = null;
  error.value = null;
  if (code.value.trim() === "") {
    return;
  }
  try {
    const preview = await props.preview(code.value);
    if (current === requestId) {
      result.value = preview;
    }
  } catch (e) {
    if (current === requestId) {
      error.value = String(e);
    }
  }
}

async function confirm(): Promise<void> {
  importing.value = true;
  try {
    await props.apply(code.value);
    open.value = false;
  } catch (e) {
    error.value = String(e);
  } finally {
    importing.value = false;
  }
}

function onOpenChange(details: { open: boolean }): void {
  if (details.open) {
    code.value = "";
    result.value = null;
    error.value = null;
  }
}
</script>

<template>
  <Dialog.Root v-model:open="open" @open-change="onOpenChange">
    <Dialog.Trigger type="button" class="secondary-button">
      <Download :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
      Importar
    </Dialog.Trigger>
    <Teleport to="body">
      <Dialog.Backdrop class="dialog-backdrop" />
      <Dialog.Positioner class="dialog-positioner">
        <Dialog.Content class="dialog import">
          <Dialog.Title class="dialog-title">Importar {{ subject }}</Dialog.Title>
          <Dialog.Description class="dialog-desc">
            Pega el código que te han compartido.
          </Dialog.Description>
          <Field.Root :invalid="error !== null">
            <Field.Label class="visually-hidden">Código compartido</Field.Label>
            <Field.Textarea
              v-model="code"
              class="code"
              rows="3"
              spellcheck="false"
              placeholder="HERR1-…"
              @input="check"
            />
          </Field.Root>
          <p v-if="error" class="message message--error" role="alert">{{ error }}</p>
          <div v-else-if="result" class="summary">
            <strong>{{ result.name }}</strong>
            <span class="detail">{{ result.detail }}</span>
            <p
              class="message"
              :class="{
                'message--ok': result.status === ImportStatus.Update || result.status === ImportStatus.New,
                'message--warn': result.status === ImportStatus.Diverged,
              }"
            >
              {{ statusMessage }}
            </p>
          </div>
          <div class="dialog-actions">
            <Dialog.CloseTrigger type="button" class="ghost-button">Cancelar</Dialog.CloseTrigger>
            <ark.button
              type="button"
              class="primary-button"
              :disabled="!result || result.status === ImportStatus.Same || importing"
              @click="confirm"
            >
              {{ result ? ACTION_LABELS[result.status] : "Importar" }}
            </ark.button>
          </div>
        </Dialog.Content>
      </Dialog.Positioner>
    </Teleport>
  </Dialog.Root>
</template>

<style scoped>
.import {
  width: min(520px, calc(100vw - 48px));
}

.code {
  box-sizing: border-box;
  width: 100%;
  padding: 8px 10px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--field);
  color: inherit;
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.8rem;
  word-break: break-all;
  resize: vertical;
}

.code[data-invalid] {
  border-color: var(--danger);
}

.summary {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin-top: 12px;
}

.detail {
  color: var(--text-muted);
  font-size: 0.8rem;
}

.message {
  margin: 8px 0 0;
  font-size: 0.85rem;
}

.dialog-actions {
  margin-top: 16px;
}

.message--ok {
  color: #16a34a;
}

.message--warn {
  color: #c19c00;
}

.message--error {
  color: var(--danger);
}
</style>
