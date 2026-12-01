<script lang="ts">
  import type { ViewMode } from "../stores/settings";

  interface Props {
    viewMode?: ViewMode;
    isDirty?: boolean;
    fileName?: string;
    onformat?: (detail: { type: string }) => void;
    onnewFile?: () => void;
    onopenFile?: () => void;
    onsaveFile?: () => void;
    onsaveFileAs?: () => void;
    onexportHtml?: () => void;
    onprintPdf?: () => void;
    ontoggleSidebar?: () => void;
    onsetViewMode?: (detail: { mode: ViewMode }) => void;
    ontoggleOutline?: () => void;
    onopenSettings?: () => void;
    onopenPalette?: () => void;
  }

  let {
    viewMode = "split",
    isDirty = false,
    fileName = "Untitled",
    onformat,
    onnewFile,
    onopenFile,
    onsaveFile,
    onsaveFileAs,
    onexportHtml,
    onprintPdf,
    ontoggleSidebar,
    onsetViewMode,
    ontoggleOutline,
    onopenSettings,
    onopenPalette,
  }: Props = $props();

  function fmt(type: string) {
    onformat?.({ type });
  }
</script>

<header class="toolbar" role="toolbar" aria-label="Main toolbar">
  <!-- File actions -->
  <div class="toolbar-group">
    <button onclick={() => onnewFile?.()} title="New file (Ctrl+T)" aria-label="New file">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="12" y1="18" x2="12" y2="12"/><line x1="9" y1="15" x2="15" y2="15"/></svg>
    </button>
    <button onclick={() => onopenFile?.()} title="Open file (Ctrl+O)" aria-label="Open file">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
    </button>
    <button
      onclick={() => onsaveFile?.()}
      class:dirty={isDirty}
      title="Save (Ctrl+S)"
      aria-label="Save file"
    >
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21H5a2 2 0 01-2-2V5a2 2 0 012-2h11l5 5v11a2 2 0 01-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></svg>
      {#if isDirty}<span class="dirty-dot" aria-hidden="true">•</span>{/if}
    </button>
    <button onclick={() => onsaveFileAs?.()} title="Save as (Ctrl+Shift+S)" aria-label="Save as">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21H5a2 2 0 01-2-2V5a2 2 0 012-2h11l5 5v11a2 2 0 01-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/><line x1="12" y1="15" x2="12" y2="19"/><line x1="10" y1="17" x2="14" y2="17"/></svg>
    </button>
  </div>

  <div class="toolbar-sep" role="separator"></div>

  <!-- Formatting -->
  <div class="toolbar-group">
    <button onclick={() => fmt("bold")} title="Bold (Ctrl+B)" aria-label="Bold">
      <strong>B</strong>
    </button>
    <button onclick={() => fmt("italic")} title="Italic (Ctrl+I)" aria-label="Italic">
      <em>I</em>
    </button>
    <button onclick={() => fmt("strikethrough")} title="Strikethrough" aria-label="Strikethrough">
      <s>S</s>
    </button>
    <button onclick={() => fmt("link")} title="Link (Ctrl+K)" aria-label="Insert link">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 007.54.54l3-3a5 5 0 00-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 00-7.54-.54l-3 3a5 5 0 007.07 7.07l1.71-1.71"/></svg>
    </button>
    <button onclick={() => fmt("code")} title="Inline code" aria-label="Inline code">
      <code>`</code>
    </button>
    <button onclick={() => fmt("codeblock")} title="Code block" aria-label="Code block">
      { "{ }" }
    </button>
    <button onclick={() => fmt("quote")} title="Blockquote" aria-label="Blockquote">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M3 21c3-3 4-6 4-9s-1.5-5-4-5"/><path d="M15 21c3-3 4-6 4-9s-1.5-5-4-5"/></svg>
    </button>
    <button onclick={() => fmt("h1")} title="Heading 1" aria-label="Heading 1">H1</button>
    <button onclick={() => fmt("h2")} title="Heading 2" aria-label="Heading 2">H2</button>
    <button onclick={() => fmt("h3")} title="Heading 3" aria-label="Heading 3">H3</button>
    <button onclick={() => fmt("ul")} title="Unordered list" aria-label="Unordered list">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1" fill="currentColor"/><circle cx="4" cy="12" r="1" fill="currentColor"/><circle cx="4" cy="18" r="1" fill="currentColor"/></svg>
    </button>
    <button onclick={() => fmt("ol")} title="Ordered list" aria-label="Ordered list">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="10" y1="6" x2="21" y2="6"/><line x1="10" y1="12" x2="21" y2="12"/><line x1="10" y1="18" x2="21" y2="18"/><text x="2" y="8" font-size="8" fill="currentColor" stroke="none" font-family="sans-serif">1</text><text x="2" y="14" font-size="8" fill="currentColor" stroke="none" font-family="sans-serif">2</text><text x="2" y="20" font-size="8" fill="currentColor" stroke="none" font-family="sans-serif">3</text></svg>
    </button>
    <button onclick={() => fmt("task")} title="Task list" aria-label="Task list">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><polyline points="8 12 11 15 16 9"/></svg>
    </button>
  </div>

  <div class="toolbar-sep" role="separator"></div>

  <!-- View mode -->
  <div class="toolbar-group" role="group" aria-label="View mode">
    <button
      class:active={viewMode === "editor"}
      onclick={() => onsetViewMode?.({ mode: "editor" })}
      title="Editor only"
      aria-label="Editor only"
      aria-pressed={viewMode === "editor"}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2.83 2.83 0 114 4L7.5 20.5 2 22l1.5-5.5L17 3z"/></svg>
    </button>
    <button
      class:active={viewMode === "split"}
      onclick={() => onsetViewMode?.({ mode: "split" })}
      title="Split view (Ctrl+E)"
      aria-label="Split view"
      aria-pressed={viewMode === "split"}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="12" y1="3" x2="12" y2="21"/></svg>
    </button>
    <button
      class:active={viewMode === "preview"}
      onclick={() => onsetViewMode?.({ mode: "preview" })}
      title="Preview only"
      aria-label="Preview only"
      aria-pressed={viewMode === "preview"}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
    </button>
  </div>

  <div class="toolbar-sep" role="separator"></div>

  <!-- Export -->
  <div class="toolbar-group">
    <button onclick={() => onexportHtml?.()} title="Export HTML" aria-label="Export HTML">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
      <span>HTML</span>
    </button>
    <button onclick={() => onprintPdf?.()} title="Print / PDF" aria-label="Print or export PDF">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 01-2-2v-5a2 2 0 012-2h16a2 2 0 012 2v5a2 2 0 01-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg>
    </button>
  </div>

  <div class="toolbar-spacer"></div>

  <!-- Outline / settings / palette / sidebar -->
  <div class="toolbar-group">
    <button onclick={() => ontoggleOutline?.()} title="Toggle outline" aria-label="Toggle outline">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="15" y2="12"/><line x1="3" y1="18" x2="18" y2="18"/></svg>
    </button>
    <button onclick={() => onopenPalette?.()} title="Command palette (Ctrl+Shift+P)" aria-label="Command palette">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
    </button>
    <button onclick={() => onopenSettings?.()} title="Settings (Ctrl+Shift+,)" aria-label="Settings">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06A1.65 1.65 0 0019.4 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z"/></svg>
    </button>
  </div>

  <!-- Sidebar toggle -->
  <button
    class="sidebar-toggle"
    onclick={() => ontoggleSidebar?.()}
    title="Toggle sidebar (Ctrl+\)"
    aria-label="Toggle sidebar"
  >
    <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
  </button>
</header>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 4px 10px;
    background: var(--color-toolbar-bg);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
    user-select: none;
    overflow-x: auto;
    min-height: var(--ui-toolbar-height, 40px);
  }

  .toolbar-group {
    display: flex;
    align-items: center;
    gap: 2px;
  }

  .toolbar-sep {
    width: 1px;
    height: 18px;
    background: var(--color-border);
    margin: 0 5px;
    flex-shrink: 0;
  }

  .toolbar-spacer {
    flex: 1;
  }

  button {
    padding: 5px 8px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12px;
    font-weight: 500;
    color: var(--color-toolbar-text);
    transition: background 0.12s, color 0.12s, border-color 0.12s;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    line-height: 1;
    min-height: 28px;
    min-width: 28px;
  }

  button svg {
    vertical-align: middle;
    flex-shrink: 0;
  }

  button:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  button.active {
    background: var(--color-toolbar-active);
    color: var(--color-accent);
    border-color: rgba(96, 165, 250, 0.35);
  }

  button.dirty {
    color: var(--color-dirty);
  }

  .dirty-dot {
    font-size: 14px;
    line-height: 1;
  }
</style>
