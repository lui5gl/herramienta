<script setup lang="ts">
import { indentWithTab } from "@codemirror/commands";
import {
  HighlightStyle,
  StreamLanguage,
  indentUnit,
  syntaxHighlighting,
} from "@codemirror/language";
import { powerShell } from "@codemirror/legacy-modes/mode/powershell";
import { python } from "@codemirror/legacy-modes/mode/python";
import { EditorState } from "@codemirror/state";
import { keymap } from "@codemirror/view";
import { tags } from "@lezer/highlight";
import { EditorView, basicSetup } from "codemirror";
import { onBeforeUnmount, onMounted, useTemplateRef, watch } from "vue";
import { ScriptLanguage } from "../types/script";

// El lenguaje se fija al montar: cada script tiene el suyo y el editor se recrea al cambiar de script.
const props = defineProps<{
  label: string;
  language: ScriptLanguage;
  readonly?: boolean;
}>();
const model = defineModel<string>({ required: true });

const PARSERS = {
  [ScriptLanguage.Powershell]: powerShell,
  [ScriptLanguage.Python]: python,
};

const INDENT = "    ";

// Colores por variable CSS: siguen al tema claro/oscuro de la ventana.
const highlight = HighlightStyle.define([
  { tag: tags.keyword, color: "var(--code-keyword)" },
  { tag: [tags.standard(tags.variableName), tags.definition(tags.variableName)], color: "var(--code-builtin)" },
  { tag: [tags.variableName, tags.propertyName], color: "var(--code-variable)" },
  { tag: tags.meta, color: "var(--code-keyword)" },
  { tag: tags.string, color: "var(--code-string)" },
  { tag: tags.comment, color: "var(--code-comment)", fontStyle: "italic" },
  { tag: tags.number, color: "var(--code-number)" },
  { tag: tags.operator, color: "var(--code-operator)" },
  { tag: tags.invalid, color: "var(--danger)" },
]);

const theme = EditorView.theme({
  "&": {
    height: "100%",
    border: "1px solid var(--border)",
    borderRadius: "14px",
    // Recorta gutter, línea activa y barras de desplazamiento a las esquinas redondeadas
    overflow: "hidden",
    backgroundColor: "var(--field)",
    color: "var(--text)",
    fontSize: "0.85rem",
  },
  "&.cm-focused": { outline: "2px solid var(--accent)", outlineOffset: "-1px" },
  ".cm-scroller": {
    fontFamily: '"Geist Mono Variable", monospace',
    lineHeight: "1.5",
  },
  ".cm-gutters": {
    border: "none",
    backgroundColor: "var(--field)",
    color: "var(--text-muted)",
  },
  ".cm-activeLine, .cm-activeLineGutter": { backgroundColor: "var(--hover)" },
  ".cm-cursor": { borderLeftColor: "var(--text)" },
  "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground":
    { backgroundColor: "color-mix(in srgb, var(--accent) 28%, transparent)" },
});

const host = useTemplateRef<HTMLDivElement>("host");
let view: EditorView | null = null;

onMounted(() => {
  if (!host.value) {
    return;
  }
  view = new EditorView({
    parent: host.value,
    state: EditorState.create({
      doc: model.value,
      extensions: [
        basicSetup,
        keymap.of([indentWithTab]),
        StreamLanguage.define(PARSERS[props.language]),
        EditorState.readOnly.of(props.readonly),
        EditorView.editable.of(!props.readonly),
        syntaxHighlighting(highlight),
        indentUnit.of(INDENT),
        theme,
        EditorView.contentAttributes.of({ "aria-label": props.label }),
        EditorView.updateListener.of((update) => {
          if (update.docChanged) {
            model.value = update.state.doc.toString();
          }
        }),
      ],
    }),
  });
});

// Cambios externos (descartar, cambiar de script) sustituyen el documento.
watch(model, (value) => {
  if (view && value !== view.state.doc.toString()) {
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: value },
    });
  }
});

onBeforeUnmount(() => {
  view?.destroy();
  view = null;
});

/** Coloca el cursor en la línea y columna (1-based) y la desplaza a la vista. */
function goTo(line: number, column: number): void {
  if (!view) {
    return;
  }
  const doc = view.state.doc;
  const target = doc.line(Math.min(Math.max(line, 1), doc.lines));
  const pos = Math.min(target.from + Math.max(column - 1, 0), target.to);
  view.dispatch({ selection: { anchor: pos }, scrollIntoView: true });
  view.focus();
}

defineExpose({ goTo });
</script>

<template>
  <div ref="host" class="code-editor" />
</template>

<style scoped>
/* Paleta inspirada en VS Code (Light+/Dark+) */
.code-editor {
  --code-keyword: #af00db;
  --code-builtin: #795e26;
  --code-variable: #001080;
  --code-string: #a31515;
  --code-comment: #008000;
  --code-number: #098658;
  --code-operator: #555555;
  display: flex;
  flex-direction: column;
  height: 100%;
}

/* Ocupa todo el alto disponible aunque el padre no tenga altura definida */
.code-editor :deep(.cm-editor) {
  flex: 1;
  min-height: 0;
}

@media (prefers-color-scheme: dark) {
  .code-editor {
    --code-keyword: #c586c0;
    --code-builtin: #dcdcaa;
    --code-variable: #9cdcfe;
    --code-string: #ce9178;
    --code-comment: #6a9955;
    --code-number: #b5cea8;
    --code-operator: #d4d4d4;
  }
}
</style>
