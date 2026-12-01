import { EditorView, keymap, lineNumbers as lineNumbersExt, highlightActiveLine as highlightActiveLineExt } from "@codemirror/view";
import { Compartment, EditorState, type Extension } from "@codemirror/state";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { search, searchKeymap, highlightSelectionMatches } from "@codemirror/search";
import { markdown, markdownLanguage } from "@codemirror/lang-markdown";
import { languages } from "@codemirror/language-data";
import { bracketMatching, indentOnInput, indentUnit, syntaxHighlighting, HighlightStyle } from "@codemirror/language";
import { autocompletion, completionKeymap, closeBrackets, closeBracketsKeymap } from "@codemirror/autocomplete";
import { tags as t } from "@lezer/highlight";
import type { EditorColorScheme } from "../stores/settings";

import { markdownKeymapExtension } from "./keymaps";
import { listContinuationKeymap } from "./lists";

export interface EditorOptions {
  content: string;
  onChange: (content: string) => void;
  onSelectionChange?: (line: number, col: number, selLen: number, lineCount: number) => void;
  wordWrap: boolean;
  lineNumbers: boolean;
  fontSize: number;
  fontFamily: string;
  lineHeight?: number;
  fontLigatures?: boolean;
  tabSize?: number;
  highlightActiveLine?: boolean;
  editorColorScheme?: EditorColorScheme;
  isDark?: boolean;
  vimMode?: boolean;
}

// Compartments for dynamic reconfiguration without recreating the editor
const wordWrapCompartment = new Compartment();
const lineNumbersCompartment = new Compartment();
const themeCompartment = new Compartment();
const highlightCompartment = new Compartment();
const activeLineCompartment = new Compartment();
const tabSizeCompartment = new Compartment();

interface PaletteTokens {
  h1: string;
  h3: string;
  strong: string;
  emphasis: string;
  strike: string;
  link: string;
  url: string;
  quote: string;
  code: string;
  codeBg: string;
  list: string;
  meta: string;
  comment: string;
  keyword: string;
  string: string;
  number: string;
  fn: string;
  type: string;
  prop: string;
  tag: string;
  operator: string;
  variable: string;
  invalid: string;
}

const DARK_SCHEMES: Record<EditorColorScheme, PaletteTokens> = {
  vivid: {
    h1: "#38bdf8",
    h3: "#60a5fa",
    strong: "#ffffff",
    emphasis: "#fde047",
    strike: "#737373",
    link: "#34d399",
    url: "#38bdf8",
    quote: "#a3a3a3",
    code: "#fb7185",
    codeBg: "rgba(255, 255, 255, 0.08)",
    list: "#f472b6",
    meta: "#737373",
    comment: "#737373",
    keyword: "#c084fc",
    string: "#4ade80",
    number: "#fb923c",
    fn: "#38bdf8",
    type: "#2dd4bf",
    prop: "#facc15",
    tag: "#f87171",
    operator: "#a3a3a3",
    variable: "#f5f5f5",
    invalid: "#ef4444",
  },
  monokai: {
    h1: "#ff6188",
    h3: "#fc9867",
    strong: "#ffffff",
    emphasis: "#ffd866",
    strike: "#727072",
    link: "#a9dc76",
    url: "#78dce8",
    quote: "#939293",
    code: "#78dce8",
    codeBg: "rgba(255, 255, 255, 0.08)",
    list: "#ff6188",
    meta: "#727072",
    comment: "#727072",
    keyword: "#ff6188",
    string: "#ffd866",
    number: "#ab9df2",
    fn: "#a9dc76",
    type: "#78dce8",
    prop: "#fc9867",
    tag: "#ff6188",
    operator: "#a3a3a3",
    variable: "#fcfcfa",
    invalid: "#ff6188",
  },
  solar: {
    h1: "#f59e0b",
    h3: "#fbbf24",
    strong: "#ffffff",
    emphasis: "#fed7aa",
    strike: "#737373",
    link: "#22d3ee",
    url: "#38bdf8",
    quote: "#a3a3a3",
    code: "#22d3ee",
    codeBg: "rgba(255, 255, 255, 0.08)",
    list: "#f59e0b",
    meta: "#737373",
    comment: "#737373",
    keyword: "#fb7185",
    string: "#a3e635",
    number: "#f97316",
    fn: "#38bdf8",
    type: "#c084fc",
    prop: "#fbbf24",
    tag: "#fb7185",
    operator: "#a3a3a3",
    variable: "#f5f5f5",
    invalid: "#ef4444",
  },
};

const LIGHT_SCHEMES: Record<EditorColorScheme, PaletteTokens> = {
  vivid: {
    h1: "#1d4ed8",
    h3: "#2563eb",
    strong: "#09090b",
    emphasis: "#9a3412",
    strike: "#71717a",
    link: "#059669",
    url: "#0284c7",
    quote: "#52525b",
    code: "#be123c",
    codeBg: "rgba(0, 0, 0, 0.055)",
    list: "#db2777",
    meta: "#71717a",
    comment: "#71717a",
    keyword: "#7c3aed",
    string: "#15803d",
    number: "#c2410c",
    fn: "#1d4ed8",
    type: "#0f766e",
    prop: "#b45309",
    tag: "#b91c1c",
    operator: "#52525b",
    variable: "#111111",
    invalid: "#dc2626",
  },
  monokai: {
    h1: "#d62851",
    h3: "#c2410c",
    strong: "#09090b",
    emphasis: "#a16207",
    strike: "#71717a",
    link: "#15803d",
    url: "#0e7490",
    quote: "#52525b",
    code: "#0e7490",
    codeBg: "rgba(0, 0, 0, 0.055)",
    list: "#d62851",
    meta: "#71717a",
    comment: "#71717a",
    keyword: "#d62851",
    string: "#a16207",
    number: "#6d28d9",
    fn: "#15803d",
    type: "#0e7490",
    prop: "#c2410c",
    tag: "#d62851",
    operator: "#52525b",
    variable: "#111111",
    invalid: "#dc2626",
  },
  solar: {
    h1: "#b45309",
    h3: "#d97706",
    strong: "#09090b",
    emphasis: "#9a3412",
    strike: "#71717a",
    link: "#0e7490",
    url: "#0284c7",
    quote: "#52525b",
    code: "#0e7490",
    codeBg: "rgba(0, 0, 0, 0.055)",
    list: "#b45309",
    meta: "#71717a",
    comment: "#71717a",
    keyword: "#be123c",
    string: "#4d7c0f",
    number: "#c2410c",
    fn: "#0284c7",
    type: "#7c3aed",
    prop: "#b45309",
    tag: "#be123c",
    operator: "#52525b",
    variable: "#111111",
    invalid: "#dc2626",
  },
};

function buildHighlightStyle(scheme: EditorColorScheme, isDark: boolean) {
  const p = (isDark ? DARK_SCHEMES : LIGHT_SCHEMES)[scheme] ?? (isDark ? DARK_SCHEMES.vivid : LIGHT_SCHEMES.vivid);
  return HighlightStyle.define([
    { tag: t.heading1, color: p.h1, fontWeight: "700", fontSize: "1.28em" },
    { tag: t.heading2, color: p.h1, fontWeight: "700", fontSize: "1.16em" },
    { tag: [t.heading3, t.heading4, t.heading5, t.heading6], color: p.h3, fontWeight: "600" },
    { tag: t.strong, color: p.strong, fontWeight: "700" },
    { tag: t.emphasis, color: p.emphasis, fontStyle: "italic" },
    { tag: t.strikethrough, color: p.strike, textDecoration: "line-through" },
    { tag: t.link, color: p.link, textDecoration: "underline" },
    { tag: t.url, color: p.url },
    { tag: t.quote, color: p.quote, fontStyle: "italic" },
    { tag: t.monospace, color: p.code, backgroundColor: p.codeBg, borderRadius: "3px" },
    { tag: t.list, color: p.list, fontWeight: "600" },
    { tag: t.contentSeparator, color: p.meta },
    { tag: [t.meta, t.processingInstruction], color: p.meta },
    { tag: t.comment, color: p.comment, fontStyle: "italic" },
    { tag: [t.keyword, t.controlKeyword, t.operatorKeyword, t.definitionKeyword], color: p.keyword, fontWeight: "500" },
    { tag: [t.string, t.special(t.string)], color: p.string },
    { tag: [t.number, t.bool, t.atom, t.null], color: p.number },
    { tag: [t.function(t.variableName), t.function(t.propertyName)], color: p.fn },
    { tag: [t.typeName, t.className, t.namespace], color: p.type },
    { tag: [t.propertyName, t.attributeName], color: p.prop },
    { tag: t.tagName, color: p.tag },
    { tag: [t.operator, t.punctuation, t.bracket], color: p.operator },
    { tag: t.variableName, color: p.variable },
    { tag: t.invalid, color: p.invalid, textDecoration: "underline wavy" },
  ]);
}

function makeTheme(options: {
  fontSize: number;
  fontFamily: string;
  lineHeight?: number;
  fontLigatures?: boolean;
  isDark?: boolean;
}) {
  return EditorView.theme(
    {
      "&": {
        fontSize: `${options.fontSize}px`,
        fontFamily: options.fontFamily,
        lineHeight: String(options.lineHeight ?? 1.65),
        height: "100%",
        color: "var(--color-text)",
        backgroundColor: "var(--color-editor-bg)",
      },
      ".cm-scroller": {
        overflow: "auto",
        fontFamily: "inherit",
        fontVariantLigatures: options.fontLigatures === false ? "none" : "normal",
      },
      ".cm-content": {
        caretColor: "var(--color-cursor)",
        padding: "16px 0 48px",
      },
      ".cm-line": {
        padding: "0 20px",
      },
      ".cm-cursor, .cm-dropCursor": {
        borderLeftColor: "var(--color-cursor)",
        borderLeftWidth: "2px",
      },
      ".cm-activeLine": {
        backgroundColor: "var(--color-editor-active-line)",
      },
      "&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection": {
        backgroundColor: "var(--color-editor-selection)",
      },
      ".cm-selectionMatch": {
        backgroundColor: "var(--color-accent-subtle)",
        borderRadius: "2px",
      },
      ".cm-matchingBracket, .cm-nonmatchingBracket": {
        backgroundColor: "var(--color-accent-subtle)",
        outline: "1px solid var(--color-accent)",
        borderRadius: "2px",
      },
      ".cm-gutters": {
        backgroundColor: "var(--color-editor-bg)",
        borderRight: "1px solid var(--color-border-subtle)",
        color: "var(--color-muted)",
        paddingRight: "4px",
        fontFamily: "inherit",
      },
      ".cm-activeLineGutter": {
        backgroundColor: "var(--color-editor-active-line)",
        color: "var(--color-text)",
      },
      ".cm-panels": {
        backgroundColor: "var(--color-toolbar-bg)",
        color: "var(--color-text)",
        borderColor: "var(--color-border)",
      },
      ".cm-searchMatch": {
        backgroundColor: "var(--color-mark-bg)",
        outline: "1px solid var(--color-dirty)",
      },
      ".cm-tooltip": {
        backgroundColor: "var(--color-surface-elevated)",
        color: "var(--color-text)",
        border: "1px solid var(--color-border)",
        borderRadius: "6px",
        boxShadow: "0 8px 24px rgba(0, 0, 0, 0.35)",
      },
      ".cm-tooltip.cm-tooltip-autocomplete > ul > li[aria-selected]": {
        backgroundColor: "var(--color-accent-subtle)",
        color: "var(--color-text)",
      },
    },
    { dark: !!options.isDark }
  );
}

function makeTabExtensions(tabSize: number): Extension[] {
  const size = tabSize === 4 ? 4 : 2;
  return [EditorState.tabSize.of(size), indentUnit.of(" ".repeat(size))];
}

export function createEditor(
  container: HTMLElement,
  options: EditorOptions
): EditorView {
  const updateListener = EditorView.updateListener.of((update) => {
    if (update.docChanged) {
      options.onChange(update.state.doc.toString());
    }
    if ((update.docChanged || update.selectionSet) && options.onSelectionChange) {
      const pos = update.state.selection.main.head;
      const line = update.state.doc.lineAt(pos);
      const col = pos - line.from + 1;
      const selLen = update.state.selection.main.to - update.state.selection.main.from;
      options.onSelectionChange(line.number, col, selLen, update.state.doc.lines);
    }
  });

  const extensions: Extension[] = [
    history(),
    markdown({ base: markdownLanguage, codeLanguages: languages }),
    highlightCompartment.of(
      syntaxHighlighting(buildHighlightStyle(options.editorColorScheme ?? "vivid", !!options.isDark))
    ),
    closeBrackets(),
    autocompletion(),
    bracketMatching(),
    indentOnInput(),
    activeLineCompartment.of(options.highlightActiveLine !== false ? highlightActiveLineExt() : []),
    highlightSelectionMatches(),
    search({ top: true }),
    keymap.of([
      ...closeBracketsKeymap,
      ...defaultKeymap,
      ...searchKeymap,
      ...historyKeymap,
      ...completionKeymap,
      indentWithTab,
      ...listContinuationKeymap,
      ...markdownKeymapExtension,
    ]),
    updateListener,
    themeCompartment.of(makeTheme(options)),
    wordWrapCompartment.of(options.wordWrap ? EditorView.lineWrapping : []),
    lineNumbersCompartment.of(options.lineNumbers ? lineNumbersExt() : []),
    tabSizeCompartment.of(makeTabExtensions(options.tabSize ?? 2)),
  ];

  const state = EditorState.create({ doc: options.content, extensions });
  return new EditorView({ state, parent: container });
}

/** Reconfigure the editor with new settings and theme without destroying it */
export function reconfigureEditor(
  view: EditorView,
  options: {
    wordWrap: boolean;
    lineNumbers: boolean;
    fontSize: number;
    fontFamily: string;
    lineHeight?: number;
    fontLigatures?: boolean;
    tabSize?: number;
    highlightActiveLine?: boolean;
    editorColorScheme?: EditorColorScheme;
    isDark?: boolean;
  }
) {
  view.dispatch({
    effects: [
      wordWrapCompartment.reconfigure(options.wordWrap ? EditorView.lineWrapping : []),
      lineNumbersCompartment.reconfigure(options.lineNumbers ? lineNumbersExt() : []),
      activeLineCompartment.reconfigure(options.highlightActiveLine !== false ? highlightActiveLineExt() : []),
      tabSizeCompartment.reconfigure(makeTabExtensions(options.tabSize ?? 2)),
      themeCompartment.reconfigure(makeTheme(options)),
      highlightCompartment.reconfigure(
        syntaxHighlighting(buildHighlightStyle(options.editorColorScheme ?? "vivid", !!options.isDark))
      ),
    ],
  });
}
