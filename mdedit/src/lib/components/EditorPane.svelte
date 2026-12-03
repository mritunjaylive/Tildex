<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { createEditor, reconfigureEditor, type SelectionSnapshot } from "../editor/setup";
  import { moveLineUpCmd, moveLineDownCmd, duplicateLineCmd, deleteLineCmd, joinLinesCmd, sortSelectedLinesAsc } from "../editor/lineOps";
  import { EditorView } from "@codemirror/view";
  import { EditorSelection } from "@codemirror/state";
  import { findNext, findPrevious, replaceNext, replaceAll, setSearchQuery, SearchQuery } from "@codemirror/search";
  import { undo, redo } from "@codemirror/commands";
  import type { Settings } from "../stores/settings";
  import type { FindOptions, ReplacePreviewItem } from "./FindReplace.svelte";
  import type { ColAlign, TableData } from "./TableEditorModal.svelte";
  import SelectionToolbar from "./SelectionToolbar.svelte";
  import ContextMenu, { type ContextMenuItem } from "./ContextMenu.svelte";

  interface Props {
    content?: string;
    settings: Settings;
    isDark?: boolean;
    isPlainText?: boolean;
    showSelectionToolbar?: boolean;
    onChange: (text: string) => void;
    onCursorChange: (line: number, col: number, selLen: number, lineCount: number, selWords?: number) => void;
    onScroll?: (view: EditorView) => void;
    onscrollProgress?: (pct: number) => void;
    onImagePaste?: (ext: string, bytes: number[]) => void;
    onAiRewrite?: (selectedText: string) => void;
  }

  let {
    content = "",
    settings,
    isDark = false,
    isPlainText = false,
    showSelectionToolbar = true,
    onChange,
    onCursorChange,
    onScroll,
    onscrollProgress,
    onImagePaste,
    onAiRewrite,
  }: Props = $props();

  let container: HTMLElement;
  let view: EditorView | null = null;
  let selectionSnapshot = $state<SelectionSnapshot | null>(null);
  let editorFocused = $state(false);
  let editorCtx = $state<{ x: number; y: number; selectedText: string } | null>(null);

  function openEditorContextMenu(e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    if (!view) return;
    const range = view.state.selection.main;
    const selectedText = range.from !== range.to ? view.state.sliceDoc(range.from, range.to) : "";
    editorCtx = { x: e.clientX, y: e.clientY, selectedText };
  }

  async function pasteClipboardToEditor() {
    if (!view) return;
    try {
      const clip = await navigator.clipboard.readText();
      if (!clip) return;
      const range = view.state.selection.main;
      const trimmed = clip.trim();
      if (!range.empty && /^https?:\/\/\S+$/i.test(trimmed)) {
        const selected = view.state.sliceDoc(range.from, range.to);
        if (!selected.startsWith("[") || !selected.includes("](")) {
          const insert = `[${selected}](${trimmed})`;
          view.dispatch({
            changes: { from: range.from, to: range.to, insert },
            selection: { anchor: range.from, head: range.from + insert.length },
            scrollIntoView: true,
          });
          view.focus();
          return;
        }
      }
      view.dispatch({
        changes: { from: range.from, to: range.to, insert: clip },
        selection: { anchor: range.from + clip.length },
        scrollIntoView: true,
      });
      view.focus();
    } catch {}
  }

  const editorCtxItems = $derived.by((): ContextMenuItem[] => {
    const sel = editorCtx?.selectedText ?? "";
    const hasSel = sel.length > 0;
    const items: ContextMenuItem[] = [
      {
        id: "cut",
        label: "Cut",
        shortcut: "Ctrl+X",
        icon: "cut",
        disabled: !hasSel,
        action: () => {
          if (!view || !hasSel) return;
          const range = view.state.selection.main;
          navigator.clipboard?.writeText(sel).catch(() => {});
          view.dispatch({ changes: { from: range.from, to: range.to, insert: "" } });
          view.focus();
        },
      },
      {
        id: "copy",
        label: "Copy",
        shortcut: "Ctrl+C",
        icon: "copy",
        disabled: !hasSel,
        action: () => {
          if (!hasSel) return;
          navigator.clipboard?.writeText(sel).catch(() => {});
          view?.focus();
        },
      },
      {
        id: "paste",
        label: "Paste",
        shortcut: "Ctrl+V",
        icon: "paste",
        action: () => { void pasteClipboardToEditor(); },
      },
      {
        id: "select-all",
        label: "Select All",
        shortcut: "Ctrl+A",
        icon: "select-all",
        action: () => {
          if (!view) return;
          view.dispatch({ selection: { anchor: 0, head: view.state.doc.length } });
          view.focus();
        },
      },
      { divider: true },
      { id: "bold", label: "Bold", shortcut: "Ctrl+B", icon: "bold", action: () => dispatchFormat("bold") },
      { id: "italic", label: "Italic", shortcut: "Ctrl+I", icon: "italic", action: () => dispatchFormat("italic") },
      { id: "code", label: "Inline Code", shortcut: "Ctrl+`", icon: "code", action: () => dispatchFormat("code") },
      { id: "link", label: "Insert Link", shortcut: "Ctrl+K", icon: "link", action: () => dispatchFormat("link") },
    ];
    if (hasSel && onAiRewrite) {
      items.push(
        { divider: true },
        {
          id: "ai-rewrite",
          label: "AI Rewrite Selection…",
          icon: "ai",
          action: () => onAiRewrite?.(sel),
        }
      );
    }
    return items;
  });
  let minimapLines = $state<{ lineIndex: number; heading: boolean; width: number }[]>([]);
  let minimapTimer: ReturnType<typeof setTimeout> | null = null;

  function recomputeMinimap() {
    if (!view || !settings.showMinimap) {
      if (minimapLines.length > 0) minimapLines = [];
      return;
    }
    const doc = view.state.doc;
    const total = doc.lines;
    const maxSample = 220;
    const step = Math.max(1, Math.ceil(total / maxSample));
    const sampled: { lineIndex: number; heading: boolean; width: number }[] = [];
    for (let ln = 1; ln <= total && sampled.length < maxSample; ln += step) {
      const text = doc.line(ln).text.trimStart();
      const heading = text.startsWith("# ") || text.startsWith("## ") || text.startsWith("### ");
      const width = Math.min(100, Math.max(8, text.length * 1.4));
      sampled.push({ lineIndex: ln - 1, heading, width });
    }
    minimapLines = sampled;
  }

  function scheduleMinimapUpdate() {
    if (!settings.showMinimap) return;
    if (minimapTimer !== null) clearTimeout(minimapTimer);
    minimapTimer = setTimeout(() => {
      minimapTimer = null;
      recomputeMinimap();
    }, 300);
  }

  onMount(() => {
    view = createEditor(container, {
      content,
      onChange: (nextText) => {
        onChange(nextText);
        scheduleMinimapUpdate();
      },
      onSelectionChange: (l, c, selLen, lineCount, snap) => {
        selectionSnapshot = snap ?? null;
        onCursorChange(l, c, selLen, lineCount, snap?.selWords ?? 0);
      },
      onImagePaste,
      wordWrap: settings.wordWrap,
      lineNumbers: settings.lineNumbers,
      fontSize: settings.fontSize,
      fontFamily: settings.fontFamily,
      lineHeight: settings.lineHeight,
      fontLigatures: settings.fontLigatures,
      tabSize: settings.tabSize,
      highlightActiveLine: settings.highlightActiveLine,
      typewriterMode: settings.typewriterMode,
      focusMode: settings.focusMode,
      focusScope: settings.focusScope,
      livePreview: settings.livePreview,
      spellCheck: settings.spellCheck,
      keymapMode: settings.keymapMode,
      editorColorScheme: settings.editorColorScheme,
      isDark,
      isPlainText,
    });

    view.scrollDOM.addEventListener("scroll", () => {
      if (!view) return;
      onScroll?.(view);
      const el = view.scrollDOM;
      const max = el.scrollHeight - el.clientHeight;
      onscrollProgress?.(max > 0 ? Math.min(100, Math.max(0, (el.scrollTop / max) * 100)) : 0);
    }, { passive: true });
    if (settings.showMinimap) recomputeMinimap();
  });

  onDestroy(() => {
    if (minimapTimer !== null) clearTimeout(minimapTimer);
    view?.destroy();
  });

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
    const typewriterMode = settings.typewriterMode;
    const focusMode = settings.focusMode;
    const focusScope = settings.focusScope;
    const livePreview = settings.livePreview;
    const spellCheck = settings.spellCheck;
    const keymapMode = settings.keymapMode;
    const editorColorScheme = settings.editorColorScheme;
    const dark = isDark;
    const plainText = isPlainText;
    if (!view) return;
    if (settings.showMinimap) scheduleMinimapUpdate();
    else if (minimapLines.length > 0) minimapLines = [];
    reconfigureEditor(view, {
      wordWrap,
      lineNumbers,
      fontSize,
      fontFamily,
      lineHeight,
      fontLigatures,
      tabSize,
      highlightActiveLine,
      typewriterMode,
      focusMode,
      focusScope,
      livePreview,
      spellCheck,
      keymapMode,
      editorColorScheme,
      isDark: dark,
      isPlainText: plainText,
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

  /** Insert arbitrary markdown text at the current cursor/selection */
  export function insertText(text: string) {
    if (!view) return;
    const range = view.state.selection.main;
    view.dispatch({
      changes: { from: range.from, to: range.to, insert: text },
      selection: { anchor: range.from + text.length },
      scrollIntoView: true,
    });
    view.focus();
  }

  /** Toggle a task list checkbox between [ ] and [x] in source lines [lineStart..lineEnd] (0-indexed) */
  export function toggleTaskAt(lineStart: number, lineEnd: number, indexInBlock: number, checked: boolean) {
    if (!view) return;
    const doc = view.state.doc;
    const startLine = Math.max(1, lineStart + 1);
    const endLine = Math.min(doc.lines, lineEnd + 1);
    let seen = 0;

    for (let ln = startLine; ln <= endLine; ln++) {
      const line = doc.line(ln);
      const m = line.text.match(/^(\s*(?:[-*+]|\d+\.)\s+\[)([ xX])(\])/);
      if (m) {
        if (seen === indexInBlock) {
          const bracketOffset = line.from + m[1].length;
          view.dispatch({
            changes: { from: bracketOffset, to: bracketOffset + 1, insert: checked ? "x" : " " },
          });
          return;
        }
        seen++;
      }
    }
  }

  /** Jump editor cursor to a specific line (1-indexed from outline; 0-indexed from preview click) */
  export function jumpToLine(lineNumber: number) {
    if (!view) return;
    const doc = view.state.doc;
    const lineIdx = Math.max(1, Math.min(lineNumber + 1, doc.lines));
    const line = doc.line(lineIdx);
    view.dispatch({
      selection: EditorSelection.cursor(line.from),
      effects: EditorView.scrollIntoView(line.from, { y: "center" }),
    });
    view.focus();
  }

  function computeMatchInfo(sq: SearchQuery): { current: number; total: number } {
    if (!view || !sq.search || !sq.valid) return { current: 0, total: 0 };
    const sel = view.state.selection.main;
    const cursor = sq.getCursor(view.state);
    let total = 0;
    let current = 0;
    let next = cursor.next();
    while (!next.done) {
      total++;
      if (next.value.from === sel.from && next.value.to === sel.to) {
        current = total;
      } else if (current === 0 && next.value.from >= sel.from) {
        current = total;
      }
      if (total >= 5000) break;
      next = cursor.next();
    }
    if (total > 0 && current === 0) current = 1;
    return { current, total };
  }

  /** Highlight matches without moving cursor, returning match count info */
  export function updateSearch(detail: FindOptions): { current: number; total: number } {
    if (!view) return { current: 0, total: 0 };
    const sq = new SearchQuery({
      search: detail.query,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
      wholeWord: detail.wholeWord,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    return computeMatchInfo(sq);
  }

  /** Find next/prev match in editor and return match count info */
  export function triggerFind(detail: FindOptions & { direction: "next" | "prev" }): { current: number; total: number } {
    if (!view) return { current: 0, total: 0 };
    const sq = new SearchQuery({
      search: detail.query,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
      wholeWord: detail.wholeWord,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    if (detail.direction === "next") findNext(view);
    else findPrevious(view);
    return computeMatchInfo(sq);
  }

  /** Replace current match */
  export function triggerReplace(detail: FindOptions & { replacement: string }): { current: number; total: number } {
    if (!view) return { current: 0, total: 0 };
    const sq = new SearchQuery({
      search: detail.query,
      replace: detail.replacement,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
      wholeWord: detail.wholeWord,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    replaceNext(view);
    return computeMatchInfo(sq);
  }

  /** Replace all matches */
  export function triggerReplaceAll(detail: FindOptions & { replacement: string }): { current: number; total: number } {
    if (!view) return { current: 0, total: 0 };
    const sq = new SearchQuery({
      search: detail.query,
      replace: detail.replacement,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
      wholeWord: detail.wholeWord,
    });
    view.dispatch({ effects: setSearchQuery.of(sq) });
    replaceAll(view);
    return computeMatchInfo(sq);
  }

  /** Preview all replacements without applying */
  export function getReplacePreview(detail: FindOptions & { replacement: string }): ReplacePreviewItem[] {
    if (!view || !detail.query) return [];
    const sq = new SearchQuery({
      search: detail.query,
      replace: detail.replacement,
      caseSensitive: detail.caseSensitive,
      regexp: detail.useRegex,
      wholeWord: detail.wholeWord,
    });
    if (!sq.valid) return [];
    const doc = view.state.doc;
    const cursor = sq.getCursor(view.state);
    const items: ReplacePreviewItem[] = [];
    let next = cursor.next();
    while (!next.done && items.length < 100) {
      const line = doc.lineAt(next.value.from);
      const before = line.text;
      const offsetStart = Math.max(0, next.value.from - line.from);
      const offsetEnd = Math.min(line.text.length, next.value.to - line.from);
      const after = before.slice(0, offsetStart) + detail.replacement + before.slice(offsetEnd);
      items.push({ line: line.number, before: before.trim(), after: after.trim() });
      next = cursor.next();
    }
    return items;
  }

  /** Run explicit line operations */
  export function runLineOp(op: "moveUp" | "moveDown" | "duplicate" | "delete" | "join" | "sort") {
    if (!view) return;
    if (op === "moveUp") moveLineUpCmd(view);
    else if (op === "moveDown") moveLineDownCmd(view);
    else if (op === "duplicate") duplicateLineCmd(view);
    else if (op === "delete") deleteLineCmd(view);
    else if (op === "join") joinLinesCmd(view);
    else if (op === "sort") sortSelectedLinesAsc(view);
    view.focus();
  }

  /** Parse Markdown table surrounding the cursor (if any) */
  export function getTableAtCursor(): TableData | null {
    if (!view) return null;
    const doc = view.state.doc;
    const cursorLn = doc.lineAt(view.state.selection.main.head).number;
    const isTableRow = (ln: number) => doc.line(ln).text.trim().startsWith("|");
    if (!isTableRow(cursorLn)) return null;

    let start = cursorLn;
    while (start > 1 && isTableRow(start - 1)) start--;
    let end = cursorLn;
    while (end < doc.lines && isTableRow(end + 1)) end++;
    if (end - start + 1 < 2) return null;

    const splitCells = (raw: string) =>
      raw
        .trim()
        .replace(/^\|/, "")
        .replace(/\|$/, "")
        .split("|")
        .map((s) => s.trim());

    const headers = splitCells(doc.line(start).text);
    const sepCells = splitCells(doc.line(start + 1).text);
    if (!sepCells.every((c) => /^:?-+:?$/.test(c))) return null;

    const alignments: ColAlign[] = headers.map((_, i) => {
      const s = sepCells[i] ?? "---";
      if (s.startsWith(":") && s.endsWith(":")) return "center";
      if (s.endsWith(":")) return "right";
      return "left";
    });

    const rows: string[][] = [];
    for (let ln = start + 2; ln <= end; ln++) {
      const cells = splitCells(doc.line(ln).text);
      rows.push(headers.map((_, i) => cells[i] ?? ""));
    }
    if (rows.length === 0) rows.push(headers.map(() => ""));

    return {
      from: doc.line(start).from,
      to: doc.line(end).to,
      headers,
      alignments,
      rows,
    };
  }

  export function replaceRange(from: number, to: number, text: string) {
    if (!view) return;
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
      scrollIntoView: true,
    });
    view.focus();
  }

  export function getSelectedText(): string {
    if (!view) return "";
    const r = view.state.selection.main;
    return r.empty ? "" : view.state.sliceDoc(r.from, r.to);
  }

  export function replaceSelection(text: string) {
    if (!view) return;
    const r = view.state.selection.main;
    view.dispatch({
      changes: { from: r.from, to: r.to, insert: text },
      selection: { anchor: r.from, head: r.from + text.length },
      scrollIntoView: true,
    });
    view.focus();
  }

  export function getView(): EditorView | null {
    return view;
  }

  export function triggerUndo() {
    if (!view) return;
    undo(view);
    view.focus();
  }

  export function triggerRedo() {
    if (!view) return;
    redo(view);
    view.focus();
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
      case "highlight":      { const s = state.sliceDoc(range.from, range.to) || "highlight"; insert = `==${s}==`; break; }
      case "sup":            { const s = state.sliceDoc(range.from, range.to) || "2"; insert = `^${s}^`; break; }
      case "sub":            { const s = state.sliceDoc(range.from, range.to) || "2"; insert = `~${s}~`; break; }
      case "link":           { const s = state.sliceDoc(range.from, range.to) || "link text"; insert = `[${s}](url)`; break; }
      case "image":          { const s = state.sliceDoc(range.from, range.to) || "alt text"; insert = `![${s}](path/to/image.png)`; break; }
      case "code":           { const s = state.sliceDoc(range.from, range.to) || "code"; insert = `\`${s}\``; break; }
      case "codeblock":      { const s = state.sliceDoc(range.from, range.to) || ""; insert = `\`\`\`\n${s}\n\`\`\``; break; }
      case "table":          { insert = `\n| Column 1 | Column 2 |\n| --- | --- |\n| Cell 1 | Cell 2 |\n`; break; }
      case "hr":             { insert = `\n---\n`; break; }
      case "quote":          { const s = state.sliceDoc(range.from, range.to) || "quote"; insert = `> ${s}`; break; }
      case "callout":        { const s = state.sliceDoc(range.from, range.to) || "Note body."; insert = `\n> [!NOTE]\n> ${s}\n`; break; }
      case "math":           { const s = state.sliceDoc(range.from, range.to) || "E = mc^2"; insert = `\n$$\n${s}\n$$\n`; break; }
      case "mermaid":        { insert = `\n\`\`\`mermaid\nflowchart LR\n  A[Start] --> B[End]\n\`\`\`\n`; break; }
      case "toc":            { insert = `\n[[TOC]]\n`; break; }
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

<div class="editor-wrapper" onfocusin={() => { editorFocused = true; }} onfocusout={() => { setTimeout(() => { if (!container?.contains(document.activeElement)) editorFocused = false; }, 120); }}>
  <div
    class="editor-pane"
    bind:this={container}
    aria-label="Markdown editor"
    role="textbox"
    aria-multiline="true"
    oncontextmenu={openEditorContextMenu}
  ></div>

  {#if settings.showMinimap}
    <div class="minimap" aria-hidden="true" title="Click to jump">
      {#each minimapLines as mm (mm.lineIndex)}
        <button
          type="button"
          class="mm-line"
          class:heading={mm.heading}
          style="width: {mm.width}%"
          aria-label="Jump to line {mm.lineIndex + 1}"
          onclick={() => jumpToLine(mm.lineIndex)}
        ></button>
      {/each}
    </div>
  {/if}
</div>

{#if showSelectionToolbar}
  <SelectionToolbar
    visible={editorFocused && !!selectionSnapshot && selectionSnapshot.selLen > 0}
    coords={selectionSnapshot?.coords ?? null}
    onformat={(t) => dispatchFormat(t)}
    onai={() => {
      if (selectionSnapshot?.selectedText) onAiRewrite?.(selectionSnapshot.selectedText);
    }}
  />
{/if}

<ContextMenu
  visible={editorCtx !== null}
  x={editorCtx?.x ?? 0}
  y={editorCtx?.y ?? 0}
  items={editorCtxItems}
  onclose={() => { editorCtx = null; }}
/>

<style>
  .editor-wrapper {
    position: relative;
    flex: 1;
    display: flex;
    overflow: hidden;
    min-height: 0;
  }

  .editor-pane {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    background: var(--color-editor-bg, #fff);
    min-height: 0;
  }

  .minimap {
    width: 64px;
    flex-shrink: 0;
    border-left: 1px solid var(--color-border-subtle);
    background: var(--color-editor-bg);
    padding: 8px 6px;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .mm-line {
    height: 2px;
    border: none;
    padding: 0;
    background: color-mix(in srgb, var(--color-muted) 45%, transparent);
    border-radius: 1px;
    cursor: pointer;
    flex-shrink: 0;
  }

  .mm-line.heading {
    height: 3px;
    background: var(--color-accent);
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
