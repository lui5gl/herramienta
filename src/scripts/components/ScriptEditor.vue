<script setup lang="ts">
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import { Menu } from "@ark-ui/vue/menu";
import {
  Ellipsis,
  History,
  ListChecks,
  LoaderCircle,
  Pencil,
  Play,
  Save,
  Share2,
  Square,
  Trash2,
} from "@lucide/vue";
import { computed, nextTick, ref, toRaw, useTemplateRef, watch } from "vue";
import ShareDialog from "../../shared/components/ShareDialog.vue";
import {
  ICON_SIZE,
  ICON_STROKE,
  LANGUAGE_LABELS,
  SCRIPT_CONTENT_MAX_CHARS,
  SCRIPT_NAME_MAX_CHARS,
} from "../constants";
import {
  RunState,
  type LintDiagnostic,
  type LintReport,
  type Script,
  type ScriptLanguage,
  type ScriptRun,
  type ScriptRunRecord,
  type ScriptVersion,
} from "../types/script";
import CodeEditor from "./CodeEditor.vue";
import HistoryDialog from "./HistoryDialog.vue";
import LanguageIcon from "./LanguageIcon.vue";
import LintPanel from "./LintPanel.vue";
import ScriptOutputPanel from "./ScriptOutputPanel.vue";
import ScriptRunLog from "./ScriptRunLog.vue";

const props = defineProps<{
  script: Script;
  run: ScriptRun | null;
  runRecords: ScriptRunRecord[];
  lint: (language: ScriptLanguage, content: string) => Promise<LintReport | null>;
  loadHistory: (id: number) => Promise<ScriptVersion[]>;
  loadShareCode: (id: number) => Promise<string>;
}>();

const emit = defineEmits<{
  save: [item: Script];
  run: [id: number];
  stop: [id: number];
  remove: [id: number];
}>();

const draft = ref<Script>(structuredClone(toRaw(props.script)));
/** El código solo se muestra al editar; un script vacío abre directo en edición. */
const editing = ref(props.script.content.trim() === "");
const deleteDialogOpen = ref(false);
const historyOpen = ref(false);
const shareOpen = ref(false);
const linting = ref(false);
const lintResult = ref<{ content: string; report: LintReport } | null>(null);
const codeEditor = useTemplateRef<InstanceType<typeof CodeEditor>>("codeEditor");
const lintPanel = useTemplateRef<InstanceType<typeof LintPanel>>("lintPanel");
const outputPanel = useTemplateRef<InstanceType<typeof ScriptOutputPanel>>("outputPanel");

// Solo un cambio guardado (nueva revisión) reinicia el borrador y cierra la edición; anotar una ejecución no lo toca.
watch(
  () => props.script.revision,
  () => {
    draft.value = structuredClone(toRaw(props.script));
    editing.value = false;
  },
);

// Los paneles se añaden bajo el editor: se acercan a la vista para que el resultado no quede oculto.
async function reveal(panel: { $el: Element } | null): Promise<void> {
  await nextTick();
  panel?.$el.scrollIntoView({ block: "nearest" });
}

// Solo una ejecución nueva: la que ya existe al abrir el script no debe mover el scroll.
watch(
  () => props.run?.startedAt,
  (startedAt) => {
    if (startedAt !== undefined) {
      void reveal(outputPanel.value);
    }
  },
);

const running = computed(() => props.run?.state === RunState.Running);
const dirty = computed(
  () =>
    draft.value.name !== props.script.name ||
    draft.value.content !== props.script.content,
);
const nameValid = computed(() => {
  const length = draft.value.name.trim().length;
  return length > 0 && length <= SCRIPT_NAME_MAX_CHARS;
});
const contentValid = computed(
  () => draft.value.content.length <= SCRIPT_CONTENT_MAX_CHARS,
);
const canSave = computed(
  () => dirty.value && nameValid.value && contentValid.value,
);
// Se ejecuta lo guardado, nunca el borrador.
const canRun = computed(() => props.script.content.trim() !== "");
// Una revisión deja de valer en cuanto cambia el código.
const lintReport = computed(() =>
  lintResult.value?.content === draft.value.content
    ? lintResult.value.report
    : null,
);

async function runLint(): Promise<void> {
  const content = draft.value.content;
  linting.value = true;
  try {
    const report = await props.lint(props.script.language, content);
    lintResult.value = report ? { content, report } : null;
    if (report) {
      void reveal(lintPanel.value);
    }
  } finally {
    linting.value = false;
  }
}

function goToDiagnostic(diagnostic: LintDiagnostic): void {
  codeEditor.value?.goTo(diagnostic.line, diagnostic.column);
}

function startEdit(): void {
  draft.value = structuredClone(toRaw(props.script));
  editing.value = true;
}

function closeEdit(): void {
  draft.value = structuredClone(toRaw(props.script));
  lintResult.value = null;
  editing.value = false;
}

// La versión restaurada queda como borrador: se confirma guardando.
function restoreVersion(version: ScriptVersion): void {
  draft.value.name = version.name;
  draft.value.content = version.content;
  editing.value = true;
}

function onMenuSelect(details: { value: string }): void {
  if (details.value === "history") {
    historyOpen.value = true;
  } else if (details.value === "share") {
    shareOpen.value = true;
  } else if (details.value === "delete") {
    deleteDialogOpen.value = true;
  }
}

function confirmRemove(): void {
  deleteDialogOpen.value = false;
  emit("remove", props.script.id);
}
</script>

<template>
  <form class="editor" @submit.prevent="canSave && emit('save', draft)">
    <div class="scroll">
    <header class="toolbar">
      <LanguageIcon class="toolbar-icon" :language="script.language" />
      <Field.Root v-if="editing" :invalid="!nameValid" class="name-field">
        <Field.Label class="visually-hidden">Nombre del script</Field.Label>
        <Field.Input
          v-model="draft.name"
          class="name-input"
          :maxlength="SCRIPT_NAME_MAX_CHARS"
        />
      </Field.Root>
      <h2 v-else class="name">{{ script.name }}</h2>
      <span v-if="editing && dirty" class="dirty-tag">Sin guardar</span>
      <span class="spacer" />
      <template v-if="editing">
        <ark.button type="button" class="ghost-button" @click="closeEdit">
          {{ dirty ? "Descartar" : "Cerrar" }}
        </ark.button>
        <ark.button
          type="button"
          class="secondary-button"
          :disabled="linting || draft.content.trim() === '' || !contentValid"
          @click="runLint"
        >
          <LoaderCircle
            v-if="linting"
            class="spin"
            :size="ICON_SIZE"
            :stroke-width="ICON_STROKE"
          />
          <ListChecks v-else :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Lint
        </ark.button>
        <ark.button type="submit" class="primary-button" :disabled="!canSave">
          <Save :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Guardar
        </ark.button>
      </template>
      <ark.button
        v-if="running"
        type="button"
        class="run-button run-button--stop"
        @click="emit('stop', script.id)"
      >
        <Square :size="ICON_SIZE" :stroke-width="0" fill="currentColor" />
        Detener
      </ark.button>
      <template v-else-if="!editing">
        <ark.button type="button" class="secondary-button" @click="startEdit">
          <Pencil :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Editar
        </ark.button>
        <ark.button
          type="button"
          class="run-button"
          :disabled="!canRun"
          :title="canRun ? 'Ejecutar el script' : 'El script está vacío: edítalo primero'"
          @click="emit('run', script.id)"
        >
          <Play :size="ICON_SIZE" :stroke-width="0" fill="currentColor" />
          Ejecutar
        </ark.button>
      </template>
      <Menu.Root @select="onMenuSelect">
          <Menu.Trigger class="icon-button" aria-label="Más acciones" title="Más acciones">
            <Ellipsis :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          </Menu.Trigger>
          <Teleport to="body">
            <Menu.Positioner>
              <Menu.Content class="popover popover--menu">
                <Menu.Item value="history" class="popover-item popover-item--action">
                  <History :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  Historial de versiones
                </Menu.Item>
                <Menu.Item
                  value="share"
                  class="popover-item popover-item--action"
                  :disabled="dirty"
                >
                  <Share2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  Compartir
                </Menu.Item>
                <Menu.Separator class="popover-separator" />
                <Menu.Item
                  value="delete"
                  class="popover-item popover-item--action popover-item--danger"
                  :disabled="running"
                >
                  <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  Eliminar
                </Menu.Item>
              </Menu.Content>
            </Menu.Positioner>
          </Teleport>
        </Menu.Root>
    </header>

      <template v-if="editing">
        <div class="code">
          <CodeEditor
            ref="codeEditor"
            v-model="draft.content"
            :language="script.language"
            :label="`Código ${LANGUAGE_LABELS[script.language]}`"
          />
        </div>
        <p v-if="!contentValid" class="hint hint--error">
          El script supera {{ SCRIPT_CONTENT_MAX_CHARS }} caracteres.
        </p>
        <LintPanel
          v-if="lintReport"
          ref="lintPanel"
          :report="lintReport"
          :language="script.language"
          @select="goToDiagnostic"
        />
      </template>
      <template v-else>
        <ScriptOutputPanel v-if="run" ref="outputPanel" :run="run" />
        <ScriptRunLog :records="runRecords" />
      </template>
    </div>

    <Dialog.Root v-model:open="deleteDialogOpen" role="alertdialog" lazy-mount unmount-on-exit>
        <Teleport to="body">
          <Dialog.Backdrop class="dialog-backdrop" />
          <Dialog.Positioner class="dialog-positioner">
            <Dialog.Content class="dialog">
              <Dialog.Title class="dialog-title"
                >¿Eliminar «{{ script.name }}»?</Dialog.Title
              >
              <Dialog.Description class="dialog-desc">
                Se borrarán el código, el historial de versiones y las ejecuciones.
                Esta acción no se puede deshacer.
              </Dialog.Description>
              <div class="dialog-actions">
                <Dialog.CloseTrigger type="button" class="ghost-button"
                  >Cancelar</Dialog.CloseTrigger
                >
                <ark.button
                  type="button"
                  class="danger-button danger-button--solid"
                  :disabled="running"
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
    <HistoryDialog
      v-model:open="historyOpen"
      :language="script.language"
      :load="() => loadHistory(script.id)"
      @restore="restoreVersion"
    />
    <ShareDialog
      v-model:open="shareOpen"
      subject="el script"
      :load="() => loadShareCode(script.id)"
    />
  </form>
</template>

<style scoped>
.editor {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  width: 100%;
  min-height: 0;
  max-width: 1200px;
  margin: 0 auto;
}

/* Solo el contenido se desplaza; la barra de acciones queda fija debajo sin tapar nada */
.scroll {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 10px;
  min-height: 0;
  margin-inline: -4px -16px;
  padding: 2px 16px 14px 4px;
  overflow-y: auto;
  scrollbar-gutter: stable;
}

/* Sin esto los paneles con overflow propio (salida) se aplastan en vez de desplazarse */
.scroll > * {
  flex-shrink: 0;
}

/* ---------- Cabecera del script ---------- */

/* Dentro del scroll para compartir borde con el contenido; queda fija arriba al desplazarse */
.toolbar {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  flex-shrink: 0;
  gap: 6px;
  align-items: center;
  padding: 6px;
  border: 1px solid var(--border);
  border-radius: 10px;
  background: var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.toolbar-icon {
  --size: 32px;
  margin-right: 4px;
}

.name {
  min-width: 0;
  margin: 0;
  overflow: hidden;
  font-size: 1rem;
  font-weight: 650;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* Compensa borde y relleno del input para que el texto no se mueva al editar */
.name-field {
  flex: 0 1 auto;
  min-width: 0;
  margin-left: -7px;
}

.dirty-tag {
  flex-shrink: 0;
  padding: 1px 7px;
  border-radius: 999px;
  background: color-mix(in srgb, var(--accent) 14%, transparent);
  color: var(--accent);
  font-size: 0.72rem;
  font-weight: 600;
}

.run-button {
  display: inline-flex;
  flex-shrink: 0;
  gap: 5px;
  align-items: center;
  height: 28px;
  padding: 0 12px;
  border: none;
  border-radius: 8px;
  background: linear-gradient(135deg, #16a34a, #0d9488);
  color: #fff;
  font: inherit;
  font-weight: 650;
  cursor: pointer;
  transition:
    transform 0.15s ease,
    box-shadow 0.15s ease,
    filter 0.15s ease;
}

.run-button:hover:not(:disabled) {
  filter: brightness(1.08);
}

.run-button:active:not(:disabled) {
  transform: scale(0.98);
}

.run-button:disabled {
  filter: grayscale(0.8);
}

.run-button--stop {
  background: linear-gradient(135deg, #f43f5e, #e11d48);
}

/* Se ajusta al texto para que la etiqueta "Sin guardar" quede junto al nombre */
.name-input {
  box-sizing: border-box;
  field-sizing: content;
  min-width: 140px;
  max-width: 100%;
  padding: 2px 6px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: 1rem;
  font-weight: 650;
}

.name-input:hover {
  border-color: var(--border);
}

.name-input:focus {
  border-color: var(--accent);
  background: var(--field);
  outline: none;
}

.name-input[data-invalid] {
  border-color: var(--danger);
}

/* Altura mínima propia y crece hasta llenar el espacio libre; los paneles de lint y salida se añaden debajo sin encogerlo */
.code {
  display: flex;
  flex: 1 0 clamp(240px, 40vh, 480px);
  flex-direction: column;
  /* Sin esto el alto m\u00ednimo ser\u00eda el del c\u00f3digo entero y desbordar\u00eda el \u00e1rea visible */
  min-height: 0;
  border-radius: 10px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.code > * {
  flex: 1;
  min-height: 0;
}

.spacer {
  flex: 1;
}

.hint {
  margin: 0;
  color: var(--text-muted);
  font-size: 0.8rem;
}

.hint--error {
  color: var(--danger);
}

.spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  to {
    rotate: 360deg;
  }
}
</style>
