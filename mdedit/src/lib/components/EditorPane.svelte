<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { createEditor, reconfigureEditor } from "../editor/setup";
  import { EditorView } from "@codemirror/view";
  import { EditorSelection } from "@codemirror/state";
  import { findNext, findPrevious, replaceNext, replaceAll, openSearchPanel, setSearchQuery, SearchQuery } from "@codemirror/search";
  import type { Settings } from "../stores/settings";

  interface Props {
    content?: string;
    settings: Settings;
    isDark?: boolean;
    onChange: (text: string) => void;
    onCursorChange: (line: number, col: number, selLen: number, lineCount: number) => void;
    onScroll?: (view: EditorView) => void;
  }

  let { content = "", settings, isDark = false, onChange, onCursorChange, onScroll }: Props = $props();

  let container: HTMLElement;
  let view: EditorView | null = null;

  onMount(() => {
    view = createEditor(container, {
      content,
      onChange,
      onSelectionChange: onCursorChange,
      wordWrap: settings.wordWrap,
      lineNumbers: settings.lineNumbers,
      fontSize: settings.fontSize,
      fontFamily: settings.fontFamily,
      lineHeight: settings.lineHeight,
      fontLigatures: settings.fontLigatures,
      tabSize: settings.tabSize,
      highlightActiveLine: settings.highlightActiveLine,
      editorColorScheme: settings.editorColorScheme,
      isDark,
    });

    // Forward scroll events for scroll sync
    if (onScroll) {
      view.scrollDOM.addEventListener("scroll", () => {
        if (view) onScroll(view);
      }, { passive: true });
    }
  });

  onDestroy(() => { view?.destroy(); });

  // Reconfigure editor live when appearance/behavior settings or theme change
  $effect(() => {
    const wordWrap = settings.wordWrap;
    const lineNumbers = settings.lineNumbers;
    const fontSize = settings.fontSize;
    const fontFamily = settings.fontFamily;
    const lineHeight = settings.lineHeight;
    const fontLigatures = settings.fontLigatures;
    const tabSize = settings.tabSize;
    const highlightActiveLine = settings.highlightActiveLine;
    const editorColorScheme = settings.editorColorScheme;
    const dark = isDark;
    if (!view) return;
    reconfigureEditor(view, {
      wordWrap,
      lineNumbers,
      fontSize,
      fontFamily,
      lineHeight,
      fontLigatures,
      tabSize,
      highlightActiveLine,
      editorColorScheme,
      isDark: dark,
    });
  });

  /** Set editor content from outside (file open / tab switch) */
  export function setContent(newContent: string) {
    if (!view) return;
    const current = view.state.doc.toString();
    if (current === newContent) return;
    view.dispatch({
      changes: { from: 0, to: current.length, insert: newContent },
    });
  }

  /** Jump editor cursor to a specific line (1-indexed from outline; 0-indexed from preview click) */
  export function jumpToLine(lineNumber: number) {
    if (!view) return;
    // Accept both 0-indexed and 1-indexed gracefully
    const doc = view.state.doc;
    const lineIdx = Math.max(1, Math.min(lineNumber + 1, doc.lines));
    const line = doc.line(lineIdx);
    view.dispatch({
      selection: EditorSelection.cursor(line.from),
      effects: EditorView.scrollIntoView(line.from, { y: "center" }),
    });
    view.focus();
  }

  /** Find text in editor */
  export function triggerFind(detail: {
    query: string;
    caseSensitive: boolean;
    useRegex: boolean;
    direction: "next" | "prev";
  }) {
    if (!view) return;
    openSearchPanel(view);
    const sq = new SearchQuery({
      search: detail.query,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    if (detail.direction === "next") findNext(view);
    else findPrevious(view);
  }

  /** Replace current match */
  export function triggerReplace(detail: {
    query: string;
    replacement: string;
    caseSensitive: boolean;
    useRegex: boolean;
  }) {
    if (!view) return;
    const sq = new SearchQuery({
      search: detail.query,
      replace: detail.replacement,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    replaceNext(view);
  }

  /** Replace all matches */
  export function triggerReplaceAll(detail: {
    query: string;
    replacement: string;
    caseSensitive: boolean;
    useRegex: boolean;
  }) {
    if (!view) return;
    const sq = new SearchQuery({
      search: detail.query,
      replace: detail.replacement,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    replaceAll(view);
  }

  /** Dispatch a toolbar formatting command */
  export function dispatchFormat(type: string) {
    if (!view) return;
    const { state, dispatch } = view;
    const range = state.selection.main;
    let insert = "";

    switch (type) {
      case "bold":           { const s = state.sliceDoc(range.from, range.to) || "bold text"; insert = `**${s}**`; break; }
      case "italic":         { const s = state.sliceDoc(range.from, range.to) || "italic text"; insert = `_${s}_`; break; }
      case "strikethrough":  { const s = state.sliceDoc(range.from, range.to) || "text"; insert = `~~${s}~~`; break; }
      case "link":           { const s = state.sliceDoc(range.from, range.to) || "link text"; insert = `[${s}](url)`; break; }
      case "code":           { const s = state.sliceDoc(range.from, range.to) || "code"; insert = `\`${s}\``; break; }
      case "codeblock":      { const s = state.sliceDoc(range.from, range.to) || ""; insert = `\`\`\`\n${s}\n\`\`\``; break; }
      case "quote":          { const s = state.sliceDoc(range.from, range.to) || "quote"; insert = `> ${s}`; break; }
      case "h1":             { const s = state.sliceDoc(range.from, range.to) || "Heading 1"; insert = `# ${s}`; break; }
      case "h2":             { const s = state.sliceDoc(range.from, range.to) || "Heading 2"; insert = `## ${s}`; break; }
      case "h3":             { const s = state.sliceDoc(range.from, range.to) || "Heading 3"; insert = `### ${s}`; break; }
      case "ul":             { const s = state.sliceDoc(range.from, range.to) || "item"; insert = `- ${s}`; break; }
      case "ol":             { const s = state.sliceDoc(range.from, range.to) || "item"; insert = `1. ${s}`; break; }
      case "task":           { const s = state.sliceDoc(range.from, range.to) || "task"; insert = `- [ ] ${s}`; break; }
      default: return;
    }

    dispatch(state.update({
      changes: { from: range.from, to: range.to, insert },
      scrollIntoView: true,
    }));
    view.focus();
  }
</script>

<div
  class="editor-pane"
  bind:this={container}
  aria-label="Markdown editor"
  role="textbox"
  aria-multiline="true"
></div>

<style>
  .editor-pane {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: var(--color-editor-bg, #fff);
    min-height: 0;
  }

  .editor-pane :global(.cm-editor) { height: 100%; outline: none; }
  .editor-pane :global(.cm-editor.cm-focused) { outline: none; }

  /* CodeMirror search panel styling */
  .editor-pane :global(.cm-search) {
    background: var(--color-toolbar-bg);
    border-top: 1px solid var(--color-border);
    padding: 4px 8px;
  }
</style>
