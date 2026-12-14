<script setup lang="ts">
import { Dialog } from "@ark-ui/vue/dialog";
import { ark } from "@ark-ui/vue/factory";
import { Field } from "@ark-ui/vue/field";
import {
  ListChecks,
  LoaderCircle,
  Play,
  Save,
  Square,
  Trash2,
  Undo2,
} from "@lucide/vue";
import { computed, nextTick, ref, toRaw, useTemplateRef, watch } from "vue";
import ShareDialog from "../../shared/components/ShareDialog.vue";
import { formatDateTime } from "../../shared/format";
import {
  ICON_SIZE,
  ICON_STROKE,
  LANGUAGE_INITIALS,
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
  type ScriptVersion,
} from "../types/script";
import CodeEditor from "./CodeEditor.vue";
import HistoryDialog from "./HistoryDialog.vue";
import LintPanel from "./LintPanel.vue";
import ScriptOutputPanel from "./ScriptOutputPanel.vue";

const props = defineProps<{
  script: Script;
  run: ScriptRun | null;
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
const deleteDialogOpen = ref(false);
const linting = ref(false);
const lintResult = ref<{ content: string; report: LintReport } | null>(null);
const codeEditor = useTemplateRef<InstanceType<typeof CodeEditor>>("codeEditor");
const lintPanel = useTemplateRef<InstanceType<typeof LintPanel>>("lintPanel");
const outputPanel = useTemplateRef<InstanceType<typeof ScriptOutputPanel>>("outputPanel");

// Solo un cambio guardado (nueva revisión) reinicia el borrador; anotar una ejecución no lo toca.
watch(
  () => props.script.revision,
  () => {
    draft.value = structuredClone(toRaw(props.script));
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
const canRun = computed(
  () => !dirty.value && props.script.content.trim() !== "",
);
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

function discard(): void {
  draft.value = structuredClone(toRaw(props.script));
}

function restoreVersion(version: ScriptVersion): void {
  draft.value.name = version.name;
  draft.value.content = version.content;
}

function confirmRemove(): void {
  deleteDialogOpen.value = false;
  emit("remove", props.script.id);
}
</script>

<template>
  <form class="editor" @submit.prevent="canSave && emit('save', draft)">
    <div class="scroll">
      <header class="hero" :class="`hero--${script.language}`">
        <span
          class="lang-avatar hero-avatar"
          :class="`lang-avatar--${script.language}`"
          aria-hidden="true"
          >{{ LANGUAGE_INITIALS[script.language] }}</span
        >
        <div class="heading">
          <Field.Root :invalid="!nameValid">
            <Field.Label class="visually-hidden">Nombre del script</Field.Label>
            <Field.Input
              v-model="draft.name"
              class="name-input"
              :maxlength="SCRIPT_NAME_MAX_CHARS"
            />
          </Field.Root>
          <dl class="meta">
            <div>
              <dt class="visually-hidden">Lenguaje</dt>
              <dd class="badge" :class="`badge--${script.language}`">
                {{ LANGUAGE_LABELS[script.language] }}
              </dd>
            </div>
            <div>
              <dt>Versión</dt>
              <dd>v{{ script.revision }}</dd>
            </div>
            <div>
              <dt>Creado</dt>
              <dd>{{ formatDateTime(script.createdAt) }}</dd>
            </div>
            <div>
              <dt>Editado</dt>
              <dd>{{ formatDateTime(script.updatedAt) }}</dd>
            </div>
            <div>
              <dt>Última ejecución</dt>
              <dd>
                {{ script.lastRunAt === null ? "Nunca" : formatDateTime(script.lastRunAt) }}
              </dd>
            </div>
          </dl>
        </div>
        <div class="header-actions">
          <ark.button
            v-if="running"
            type="button"
            class="run-button run-button--stop"
            @click="emit('stop', script.id)"
          >
            <span class="run-icon"
              ><Square :size="13" :stroke-width="0" fill="currentColor"
            /></span>
            Detener
          </ark.button>
          <ark.button
            v-else
            type="button"
            class="run-button"
            :disabled="!canRun"
            :title="dirty ? 'Guarda los cambios para ejecutar' : 'Ejecutar el script'"
            @click="emit('run', script.id)"
          >
            <span class="run-icon"
              ><Play :size="13" :stroke-width="0" fill="currentColor"
            /></span>
            Ejecutar
          </ark.button>
        </div>
      </header>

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
      <ScriptOutputPanel v-if="run" ref="outputPanel" :run="run" />
    </div>

    <footer class="actions" :class="{ 'actions--dirty': dirty }">
      <Dialog.Root v-model:open="deleteDialogOpen" role="alertdialog">
        <Dialog.Trigger type="button" class="danger-button" :disabled="running">
          <Trash2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
          Eliminar
        </Dialog.Trigger>
        <Teleport to="body">
          <Dialog.Backdrop class="dialog-backdrop" />
          <Dialog.Positioner class="dialog-positioner">
            <Dialog.Content class="dialog">
              <Dialog.Title class="dialog-title"
                >¿Eliminar «{{ script.name }}»?</Dialog.Title
              >
              <Dialog.Description class="dialog-desc">
                Se borrará el código guardado. Esta acción no se puede deshacer.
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
        :language="script.language"
        :load="() => loadHistory(script.id)"
        @restore="restoreVersion"
      />
      <ShareDialog
        subject="el script"
        :load="() => loadShareCode(script.id)"
        :disabled="dirty"
      />
      <span class="spacer" />
      <span v-if="dirty" class="hint">Guarda para ejecutar los cambios</span>
      <ark.button
        type="button"
        class="ghost-button"
        :disabled="!dirty"
        @click="discard"
      >
        <Undo2 :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
        Descartar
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
    </footer>
  </form>
</template>

<style scoped>
.editor {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 14px;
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
  gap: 14px;
  min-height: 0;
  margin-inline: -4px -16px;
  padding: 2px 16px 4px 4px;
  overflow-y: auto;
  scrollbar-gutter: stable;
}

/* Sin esto los paneles con overflow propio (salida) se aplastan en vez de desplazarse */
.scroll > * {
  flex-shrink: 0;
}

/* ---------- Cabecera del script ---------- */

.hero {
  --lang-a: #2b6cb0;
  --lang-b: #06b6d4;
  display: flex;
  gap: 16px;
  align-items: center;
  padding: 18px 20px;
  border: 1px solid var(--border);
  border-radius: 16px;
  background:
    radial-gradient(420px 180px at 0% 0%, color-mix(in srgb, var(--lang-a) 16%, transparent), transparent 70%),
    radial-gradient(420px 200px at 100% 100%, color-mix(in srgb, var(--lang-b) 12%, transparent), transparent 70%),
    var(--surface);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.hero--python {
  --lang-a: #3776ab;
  --lang-b: #f2c12e;
}

.hero-avatar {
  width: 52px;
  height: 52px;
  border-radius: 15px;
  font-size: 1.05rem;
}

.run-button {
  display: inline-flex;
  flex-shrink: 0;
  gap: 10px;
  align-items: center;
  height: 42px;
  margin-left: 4px;
  padding: 0 18px 0 6px;
  border: none;
  border-radius: 999px;
  background: linear-gradient(135deg, #16a34a, #0d9488);
  color: #fff;
  font: inherit;
  font-weight: 650;
  box-shadow: 0 8px 22px color-mix(in srgb, #16a34a 38%, transparent);
  cursor: pointer;
  transition:
    transform 0.15s ease,
    box-shadow 0.15s ease,
    filter 0.15s ease;
}

.run-button:hover:not(:disabled) {
  box-shadow: 0 12px 28px color-mix(in srgb, #16a34a 48%, transparent);
  transform: translateY(-1px);
}

.run-button:active:not(:disabled) {
  transform: scale(0.98);
}

.run-button:disabled {
  box-shadow: none;
  filter: grayscale(0.8);
}

.run-button--stop {
  background: linear-gradient(135deg, #f43f5e, #e11d48);
  box-shadow: 0 8px 22px color-mix(in srgb, #e11d48 38%, transparent);
}

.run-icon {
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.22);
}

.run-button--stop .run-icon {
  animation: ring 1.4s ease-out infinite;
}

@keyframes ring {
  0% {
    box-shadow: 0 0 0 0 rgba(255, 255, 255, 0.5);
  }
  100% {
    box-shadow: 0 0 0 10px transparent;
  }
}

.heading {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.header-actions {
  display: flex;
  flex-shrink: 0;
  gap: 6px;
  align-items: center;
}

.meta {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  align-items: center;
  margin: 0;
  color: var(--text-muted);
  font-size: 0.76rem;
}

.meta > div {
  display: flex;
  gap: 4px;
  align-items: center;
  height: 24px;
  padding: 0 9px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: color-mix(in srgb, var(--surface) 70%, transparent);
  white-space: nowrap;
}

.meta > div:has(.badge) {
  padding: 0;
  border: none;
  background: none;
}

.meta dd {
  margin: 0;
  color: var(--text);
}

.meta dt::after {
  content: ":";
}

.badge {
  display: inline-flex;
  align-items: center;
  height: 24px;
  padding: 0 10px;
  border-radius: 999px;
  font-weight: 600;
}

.badge--powershell {
  background: color-mix(in srgb, #2b6cb0 18%, transparent);
  color: #2b6cb0;
}

.badge--python {
  background: color-mix(in srgb, #c19c00 20%, transparent);
  color: #a07f00;
}

.name-input {
  box-sizing: border-box;
  width: 100%;
  margin-left: -8px;
  padding: 2px 8px;
  border: 1px solid transparent;
  border-radius: 8px;
  background: transparent;
  color: inherit;
  font: inherit;
  font-size: 1.4rem;
  font-weight: 650;
  letter-spacing: -0.02em;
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

/* Altura propia: los paneles de lint y salida se añaden debajo sin encoger el editor */
.code {
  display: flex;
  flex: none;
  flex-direction: column;
  height: clamp(240px, 40vh, 480px);
  border-radius: 14px;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
}

.code > * {
  flex: 1;
  min-height: 0;
}

/* Se resalta cuando hay cambios sin guardar */
.actions {
  display: flex;
  flex-shrink: 0;
  gap: 8px;
  align-items: center;
  margin: 0 0 16px;
  container-type: inline-size;
  padding: 8px 8px 8px 10px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: color-mix(in srgb, var(--surface) 94%, transparent);
  backdrop-filter: blur(16px) saturate(160%);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.1);
  transition:
    border-color 0.2s ease,
    box-shadow 0.2s ease;
}

.actions--dirty {
  border-color: color-mix(in srgb, var(--accent) 45%, transparent);
  box-shadow:
    0 10px 30px rgba(0, 0, 0, 0.12),
    0 0 0 3px color-mix(in srgb, var(--accent) 12%, transparent);
}

.spacer {
  flex: 1;
}

.hint {
  margin: 0;
  color: var(--text-muted);
  font-size: 0.8rem;
}

.actions .hint {
  flex-shrink: 0;
  white-space: nowrap;
}

/* Umbral = ancho que necesitan los botones más el aviso; por debajo solo lo leen los lectores de pantalla */
@container (max-width: 860px) {
  .actions .hint {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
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
