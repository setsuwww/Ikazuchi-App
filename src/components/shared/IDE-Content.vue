<script setup>
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from "vue";
import { EditorState, Compartment } from "@codemirror/state";
import { EditorView, keymap, lineNumbers, highlightActiveLine, highlightActiveLineGutter, drawSelection, dropCursor, rectangularSelection, crosshairCursor, highlightSpecialChars, placeholder as editorPlaceholder } from "@codemirror/view";
import { defaultHighlightStyle, syntaxHighlighting, bracketMatching, indentOnInput, foldGutter, foldKeymap } from "@codemirror/language";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { searchKeymap } from "@codemirror/search";
import { autocompletion, completionKeymap } from "@codemirror/autocomplete";

import { debounce } from "../../lib/utils/timing";

const props = defineProps({
  modelValue: {
    type: String,
    default: "",
  },
  language: {
    type: String,
    default: "javascript",
  },
  readonly: {
    type: Boolean,
    default: false,
  },
  placeholder: {
    type: String,
    default: "Start writing your code...",
  },
  fontSize: {
    type: Number,
    default: 14,
  },
  tabSize: {
    type: Number,
    default: 2,
  },
  lineWrapping: {
    type: Boolean,
    default: false,
  },
});

const emit = defineEmits([
  "update:modelValue",
  "change",
  "ready",
]);

const editorElement = ref(null);
// shallowRef mencegah Vue membungkus instance internal CodeMirror EditorView ke dalam deep Proxy
const editorView = shallowRef(null);

const languageCompartment = new Compartment();
const editableCompartment = new Compartment();
const wrappingCompartment = new Compartment();
const tabSizeCompartment = new Compartment();

const supportedLanguages = [
  "javascript",
  "typescript",
  "jsx",
  "tsx",
  "html",
  "css",
  "json",
  "vue",
  "astro",
  "svelte",
];

const currentLanguage = computed(() => {
  return props.language.toLowerCase();
});

const languageExtensionCache = new Map();
let languageRequestId = 0;
let lastEmittedValue = props.modelValue;
let isUnmounted = false;

// Serialize document only once per debounce window to avoid full-string allocations per keystroke.
const emitDocumentChange = debounce(() => {
  if (!editorView.value) return;
  const value = editorView.value.state.doc.toString();
  lastEmittedValue = value;
  emit("update:modelValue", value);
  emit("change", value);
}, 90);

function normalizeLanguageKey(language) {
  switch (language.toLowerCase()) {
    case "js":
    case "javascript":
    case "mjs":
    case "cjs":
      return "js";
    case "ts":
    case "typescript":
      return "ts";
    case "jsx":
      return "jsx";
    case "tsx":
      return "tsx";
    case "html":
    case "htm":
    case "vue":
    case "astro":
    case "svelte":
      return "html";
    case "css":
      return "css";
    case "json":
      return "json";
    default:
      return "plain";
  }
}

async function loadLanguageExtension(language) {
  const key = normalizeLanguageKey(language);
  if (key === "plain") return [];

  if (languageExtensionCache.has(key)) {
    return languageExtensionCache.get(key);
  }

  let extension = [];

  if (key === "js" || key === "ts" || key === "jsx" || key === "tsx") {
    const { javascript } = await import("@codemirror/lang-javascript");
    extension = javascript({
      jsx: key === "jsx" || key === "tsx",
      typescript: key === "ts" || key === "tsx",
    });
  } else if (key === "html") {
    const { html } = await import("@codemirror/lang-html");
    extension = html();
  } else if (key === "css") {
    const { css } = await import("@codemirror/lang-css");
    extension = css();
  } else if (key === "json") {
    const { json } = await import("@codemirror/lang-json");
    extension = json();
  }

  languageExtensionCache.set(key, extension);
  return extension;
}

const editorTheme = EditorView.theme(
  {
    "&": {
      height: "100%",
      fontSize: `${props.fontSize}px`,
      backgroundColor: "#ffffff",
      color: "#27272a",
    },

    ".cm-scroller": {
      fontFamily:
        "'SFMono-Regular', Consolas, 'Liberation Mono', monospace",
      lineHeight: "1.7",
      overflow: "auto",
    },

    ".cm-content": {
      padding: "12px 0",
      caretColor: "#7c3aed",
      minHeight: "100%",
    },

    ".cm-line": {
      padding: "0 16px",
    },

    ".cm-gutters": {
      backgroundColor: "#fafafa",
      color: "#a1a1aa",
      border: "none",
      borderRight: "1px solid #e4e4e7",
      minWidth: "52px",
    },

    ".cm-lineNumbers .cm-gutterElement": {
      padding: "0 12px 0 8px",
      minWidth: "40px",
      textAlign: "right",
    },

    ".cm-activeLine": {
      backgroundColor: "#f4f4f5",
    },

    ".cm-activeLineGutter": {
      backgroundColor: "#f4f4f5",
      color: "#52525b",
    },

    ".cm-selectionBackground": {
      backgroundColor: "#ddd6fe !important",
    },

    "&.cm-focused .cm-selectionBackground": {
      backgroundColor: "#c4b5fd !important",
    },

    ".cm-cursor": {
      borderLeftColor: "#7c3aed",
      borderLeftWidth: "2px",
    },

    ".cm-matchingBracket": {
      backgroundColor: "#ede9fe",
      outline: "1px solid #c4b5fd",
    },

    ".cm-tooltip": {
      border: "1px solid #e4e4e7",
      backgroundColor: "#ffffff",
    },

    ".cm-foldGutter": {
      width: "14px",
    },

    ".cm-placeholder": {
      color: "#a1a1aa",
    },

    "&.cm-focused": {
      outline: "none",
    },
  },
  {
    dark: false,
  },
);

function createEditor() {
  const state = EditorState.create({
    doc: props.modelValue,

    extensions: [
      lineNumbers(),
      highlightActiveLineGutter(),
      highlightActiveLine(),
      highlightSpecialChars(),
      drawSelection(),
      dropCursor(),
      rectangularSelection(),
      crosshairCursor(),
      bracketMatching(),
      indentOnInput(),
      foldGutter(),
      history(),
      autocompletion(),
      syntaxHighlighting(defaultHighlightStyle, {
        fallback: true,
      }),

      languageCompartment.of([]),

      editableCompartment.of(
        EditorView.editable.of(!props.readonly),
      ),

      wrappingCompartment.of(
        props.lineWrapping ? EditorView.lineWrapping : [],
      ),

      tabSizeCompartment.of(EditorState.tabSize.of(props.tabSize)),

      editorPlaceholder(props.placeholder),

      editorTheme,

      keymap.of([
        ...defaultKeymap,
        ...historyKeymap,
        ...foldKeymap,
        ...searchKeymap,
        ...completionKeymap,
        indentWithTab,
      ]),

      EditorView.updateListener.of((update) => {
        if (!update.docChanged) return;
        emitDocumentChange();
      }),
    ],
  });

  editorView.value = new EditorView({
    state,
    parent: editorElement.value,
  });

  void updateLanguage(currentLanguage.value);
  emit("ready", editorView.value);
}

function focus() {
  editorView.value?.focus();
}

function getValue() {
  return editorView.value?.state.doc.toString() ?? "";
}

function setValue(value) {
  if (!editorView.value) return;

  const view = editorView.value;
  const currentValue = view.state.doc.toString();

  if (currentValue === value) return;

  emitDocumentChange.cancel();
  lastEmittedValue = value;
  view.dispatch({
    changes: {
      from: 0,
      to: view.state.doc.length,
      insert: value,
    },
  });
}

async function updateLanguage(language) {
  if (!editorView.value || isUnmounted) return;

  const requestId = ++languageRequestId;
  try {
    const extension = await loadLanguageExtension(language);
    if (isUnmounted || !editorView.value || requestId !== languageRequestId) {
      return;
    }

    editorView.value.dispatch({
      effects: languageCompartment.reconfigure(extension),
    });
  } catch (error) {
    console.warn("Failed to load editor syntax grammar:", error);
  }
}

watch(
  () => props.modelValue,
  (value) => {
    if (value === lastEmittedValue) return;
    if (value !== getValue()) {
      setValue(value);
    }
  },
);

watch(
  () => props.language,
  (value) => {
    void updateLanguage(value);
  },
);

watch(
  () => props.readonly,
  (value) => {
    editorView.value?.dispatch({
      effects: editableCompartment.reconfigure(
        EditorView.editable.of(!value),
      ),
    });
  },
);

watch(
  () => props.lineWrapping,
  (value) => {
    editorView.value?.dispatch({
      effects: wrappingCompartment.reconfigure(
        value ? EditorView.lineWrapping : [],
      ),
    });
  },
);

watch(
  () => props.fontSize,
  (value) => {
    editorView.value?.dom.style.setProperty(
      "font-size",
      `${value}px`,
    );
  },
);

watch(
  () => props.tabSize,
  (value) => {
    editorView.value?.dispatch({
      effects: tabSizeCompartment.reconfigure(
        EditorState.tabSize.of(value),
      ),
    });
  },
);

onMounted(() => {
  createEditor();
});

onBeforeUnmount(() => {
  isUnmounted = true;
  emitDocumentChange.cancel();
  editorView.value?.destroy();
  editorView.value = null;
});

defineExpose({
  focus,
  getValue,
  setValue,
  editorView,
  supportedLanguages,
});
</script>

<template>
  <div class="ide-content">
    <div ref="editorElement" class="ide-editor"></div>
  </div>
</template>

<style scoped>
.ide-content {
  width: 100%;
  height: 100%;
  min-height: 0;
  overflow: hidden;
  background: #fff;
}

.ide-editor {
  width: 100%;
  height: 100%;
  min-height: 0;
}

.ide-editor :deep(.cm-editor) {
  height: 100%;
  max-height: calc(70 * 1.7 * 1em + 24px);
}

.ide-editor :deep(.cm-scroller) {
  height: 100%;
  overflow: auto;
}
</style>
