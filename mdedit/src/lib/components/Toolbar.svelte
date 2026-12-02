<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { ViewMode } from "../stores/settings";

  type RibbonTab = "home" | "insert" | "view" | "tools" | "export" | "help";

  interface Props {
    viewMode?: ViewMode;
    isDirty?: boolean;
    fileName?: string;
    scrollSync?: boolean;
    ribbonLabels?: boolean;
    focusMode?: boolean;
    typewriterMode?: boolean;
    zenMode?: boolean;
    sidebarVisible?: boolean;
    showOutline?: boolean;
    showKnowledge?: boolean;
    hasSplitPane?: boolean;
    onformat?: (detail: { type: string }) => void;
    onundo?: () => void;
    onredo?: () => void;
    onnewFile?: () => void;
    onopenTemplates?: () => void;
    onopenFile?: () => void;
    onsaveFile?: () => void;
    onsaveFileAs?: () => void;
    oncopyHtml?: () => void;
    onexportHtml?: () => void;
    onprintPdf?: () => void;
    ontoggleSidebar?: () => void;
    onsetViewMode?: (detail: { mode: ViewMode }) => void;
    ontoggleScrollSync?: () => void;
    ontoggleRibbonLabels?: () => void;
    ontoggleFocusMode?: () => void;
    ontoggleTypewriter?: () => void;
    ontoggleZenMode?: () => void;
    ontoggleOutline?: () => void;
    ontoggleKnowledge?: () => void;
    ontoggleSplitPane?: () => void;
    onopenFind?: () => void;
    onopenFindInFolder?: () => void;
    onopenTableEditor?: () => void;
    onopenHistory?: () => void;
    onopenGit?: () => void;
    onopenGraph?: () => void;
    onopenCalendar?: () => void;
    onopenStats?: () => void;
    onopenAi?: () => void;
    onopenEncrypt?: () => void;
    onopenUndoTimeline?: () => void;
    onopenTrash?: () => void;
    onopenPlugins?: () => void;
    onstartPresentation?: () => void;
    onopenSettings?: () => void;
    onopenPalette?: () => void;
    onopenWelcome?: () => void;
    onopenSampleMarkdown?: () => void;
    onopenUserGuide?: () => void;
    onopenAbout?: () => void;
  }

  let {
    viewMode = "split",
    isDirty = false,
    fileName = "Untitled",
    scrollSync = true,
    ribbonLabels = false,
    focusMode = false,
    typewriterMode = false,
    zenMode = false,
    sidebarVisible = true,
    showOutline = false,
    showKnowledge = false,
    hasSplitPane = false,
    onformat,
    onundo,
    onredo,
    onnewFile,
    onopenTemplates,
    onopenFile,
    onsaveFile,
    onsaveFileAs,
    oncopyHtml,
    onexportHtml,
    onprintPdf,
    ontoggleSidebar,
    onsetViewMode,
    ontoggleScrollSync,
    ontoggleRibbonLabels,
    ontoggleFocusMode,
    ontoggleTypewriter,
    ontoggleZenMode,
    ontoggleOutline,
    ontoggleKnowledge,
    ontoggleSplitPane,
    onopenFind,
    onopenFindInFolder,
    onopenTableEditor,
    onopenHistory,
    onopenGit,
    onopenGraph,
    onopenCalendar,
    onopenStats,
    onopenAi,
    onopenEncrypt,
    onopenUndoTimeline,
    onopenTrash,
    onopenPlugins,
    onstartPresentation,
    onopenSettings,
    onopenPalette,
    onopenWelcome,
    onopenSampleMarkdown,
    onopenUserGuide,
    onopenAbout,
  }: Props = $props();

  let activeTab = $state<RibbonTab>("home");
  let collapsed = $state(false);

  const tabs: { id: RibbonTab; label: string }[] = [
    { id: "home", label: "Home" },
    { id: "insert", label: "Insert" },
    { id: "view", label: "View" },
    { id: "tools", label: "Tools" },
    { id: "export", label: "Export" },
    { id: "help", label: "Help" },
  ];

  function selectTab(id: RibbonTab) {
    if (activeTab === id && collapsed) {
      collapsed = false;
    } else {
      activeTab = id;
      collapsed = false;
    }
  }

  function fmt(type: string) {
    onformat?.({ type });
  }

  let isMaximized = $state(false);
  onMount(() => {
    try {
      const win = getCurrentWindow();
      win.isMaximized().then((m) => { isMaximized = m; }).catch(() => {});
      const unlisten = win.onResized(async () => {
        try { isMaximized = await win.isMaximized(); } catch {}
      });
      return () => { unlisten.then((fn) => fn()).catch(() => {}); };
    } catch {}
  });

  function winMinimize() {
    try { getCurrentWindow().minimize(); } catch {}
  }
  async function winToggleMax() {
    try {
      const win = getCurrentWindow();
      await win.toggleMaximize();
      isMaximized = await win.isMaximized();
    } catch {}
  }
  function winClose() {
    try { getCurrentWindow().close(); } catch {}
  }
</script>

<header class="ribbon-shell" aria-label="Title bar and ribbon menu">
  <!-- Title Bar (VS Code / MS Word integrated bar with Quick Save, Undo, Redo + Window Controls) -->
  <div class="title-bar">
    <div class="title-left">
      <span class="app-brand" title="Tildex">
        <svg width="16" height="16" viewBox="0 0 120 120" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
          <rect width="120" height="120" rx="24" fill="#0F172A" />
          <path d="M40 66 C48 56, 54 56, 60 64 C66 72, 72 72, 80 62" fill="none" stroke="#34D399" stroke-width="10" stroke-linecap="round" />
        </svg>
      </span>
      <button
        type="button"
        class="title-qat-btn"
        class:dirty={isDirty}
        onclick={() => onsaveFile?.()}
        title="Save (Ctrl+S)"
        aria-label="Save"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21H5a2 2 0 01-2-2V5a2 2 0 012-2h11l5 5v11a2 2 0 01-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></svg>
        {#if isDirty}<span class="dirty-dot" aria-hidden="true">•</span>{/if}
      </button>
      <button
        type="button"
        class="title-qat-btn"
        onclick={() => onundo?.()}
        title="Undo (Ctrl+Z)"
        aria-label="Undo"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v6h6"/><path d="M21 17a9 9 0 00-9-9 9 9 0 00-6 2.3L3 13"/></svg>
      </button>
      <button
        type="button"
        class="title-qat-btn"
        onclick={() => onredo?.()}
        title="Redo (Ctrl+Y)"
        aria-label="Redo"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 7v6h-6"/><path d="M3 17a9 9 0 019-9 9 9 0 016 2.3L21 13"/></svg>
      </button>
    </div>

    <div class="title-drag" data-tauri-drag-region>
      <span class="title-doc" data-tauri-drag-region>
        {fileName || "Untitled"}{isDirty ? " •" : ""} — Tildex
      </span>
    </div>

    <div class="window-controls" role="group" aria-label="Window controls">
      <button type="button" class="win-btn" onclick={winMinimize} title="Minimize" aria-label="Minimize window">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><line x1="5" y1="12" x2="19" y2="12"/></svg>
      </button>
      <button type="button" class="win-btn" onclick={winToggleMax} title={isMaximized ? "Restore" : "Maximize"} aria-label={isMaximized ? "Restore window" : "Maximize window"}>
        {#if isMaximized}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="7" y="7" width="12" height="12" rx="1"/><path d="M5 15H4a1 1 0 01-1-1V4a1 1 0 011-1h10a1 1 0 011 1v1"/></svg>
        {:else}
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="1.5"/></svg>
        {/if}
      </button>
      <button type="button" class="win-btn close" onclick={winClose} title="Close" aria-label="Close window">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="6" y1="6" x2="18" y2="18"/><line x1="18" y1="6" x2="6" y2="18"/></svg>
      </button>
    </div>
  </div>

  <!-- Row 1: Tabbed Categories + Global Status Controls -->
  <div class="ribbon-tabs-row">
    <div class="tab-strip" role="tablist" aria-label="Feature groups">
      {#each tabs as tab}
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === tab.id && !collapsed}
          class="ribbon-tab"
          class:active={activeTab === tab.id && !collapsed}
          onclick={() => selectTab(tab.id)}
        >
          {tab.label}
        </button>
      {/each}
    </div>

    <div class="tab-spacer"></div>

    <div class="quick-right">
      <div class="view-pill" role="group" aria-label="View mode">
        <button class:active={viewMode === "editor"} onclick={() => onsetViewMode?.({ mode: "editor" })} title="Editor only">Edit</button>
        <button class:active={viewMode === "split"} onclick={() => onsetViewMode?.({ mode: "split" })} title="Split view (Ctrl+E)">Split</button>
        <button class:active={viewMode === "preview"} onclick={() => onsetViewMode?.({ mode: "preview" })} title="Preview only">Preview</button>
      </div>

      <button
        type="button"
        class="pill-toggle"
        class:active={scrollSync}
        onclick={() => ontoggleScrollSync?.()}
        title="Enable or disable editor & preview scroll sync"
        aria-pressed={scrollSync}
      >
        Sync: {scrollSync ? "On" : "Off"}
      </button>

      <button
        type="button"
        class="icon-btn"
        class:active={ribbonLabels}
        onclick={() => ontoggleRibbonLabels?.()}
        title={ribbonLabels ? "Compact ribbon (icons + tooltips)" : "Expand ribbon (show names below icons)"}
        aria-label="Toggle ribbon icon labels"
        aria-pressed={ribbonLabels}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="7" height="7" rx="1"/><rect x="14" y="4" width="7" height="7" rx="1"/><line x1="3" y1="16" x2="10" y2="16"/><line x1="14" y1="16" x2="21" y2="16"/><line x1="3" y1="20" x2="8" y2="20"/><line x1="14" y1="20" x2="19" y2="20"/></svg>
      </button>

      <button class="icon-btn" class:active={sidebarVisible} onclick={() => ontoggleSidebar?.()} title="Toggle explorer sidebar (Ctrl+\)" aria-label="Toggle sidebar">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
      </button>
      <button class="icon-btn" onclick={() => onopenPalette?.()} title="Command palette (Ctrl+Shift+P)" aria-label="Command palette">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
      </button>
      <button class="icon-btn" onclick={() => onopenSettings?.()} title="Settings (Ctrl+Shift+,)" aria-label="Settings">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06A1.65 1.65 0 0019.4 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z"/></svg>
      </button>
      <button class="icon-btn" onclick={() => onopenAbout?.()} title="About Tildex" aria-label="About Tildex">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>
      </button>
      <button class="icon-btn" onclick={() => { collapsed = !collapsed; }} title={collapsed ? "Expand ribbon" : "Collapse ribbon"} aria-label="Toggle ribbon bar">
        {#if collapsed}
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polyline points="6 9 12 15 18 9"/></svg>
        {:else}
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polyline points="18 15 12 9 6 15"/></svg>
        {/if}
      </button>
    </div>
  </div>

  <!-- Row 2: Active Tab Action Panel (Icons + Tooltips, optionally expanded with names below) -->
  {#if !collapsed}
    <div class="ribbon-panel" class:with-labels={ribbonLabels} role="tabpanel" aria-label="{activeTab} actions">
      {#if activeTab === "home"}
        <div class="ribbon-group">
          <button onclick={() => onnewFile?.()} title="New file (Ctrl+T)" aria-label="New file">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="12" y1="18" x2="12" y2="12"/><line x1="9" y1="15" x2="15" y2="15"/></svg>
            <span class="btn-label">New</span>
          </button>
          <button onclick={() => onopenFile?.()} title="Open file (Ctrl+O)" aria-label="Open file">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
            <span class="btn-label">Open</span>
          </button>
          <button onclick={() => onopenTemplates?.()} title="New from template" aria-label="Templates">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M9 21V9"/></svg>
            <span class="btn-label">Template</span>
          </button>
          <button onclick={() => onsaveFileAs?.()} title="Save As copy (Ctrl+Shift+S)" aria-label="Save As">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/><path d="M12 18v-6"/><path d="M9 15l3 3 3-3"/></svg>
            <span class="btn-label">Save As</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => fmt("bold")} title="Bold (Ctrl+B)" aria-label="Bold">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4h8a4 4 0 014 4 4 4 0 01-4 4H6z"/><path d="M6 12h9a4 4 0 014 4 4 4 0 01-4 4H6z"/></svg>
            <span class="btn-label">Bold</span>
          </button>
          <button onclick={() => fmt("italic")} title="Italic (Ctrl+I)" aria-label="Italic">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="4" x2="10" y2="4"/><line x1="14" y1="20" x2="5" y2="20"/><line x1="15" y1="4" x2="9" y2="20"/></svg>
            <span class="btn-label">Italic</span>
          </button>
          <button onclick={() => fmt("strikethrough")} title="Strikethrough (~~text~~)" aria-label="Strikethrough">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 4H9a3 3 0 00-2.83 4"/><path d="M14 12a4 4 0 010 8H6"/><line x1="4" y1="12" x2="20" y2="12"/></svg>
            <span class="btn-label">Strike</span>
          </button>
          <button onclick={() => fmt("highlight")} title="Highlight (==text==)" aria-label="Highlight">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 11l-6 6v3h9l3-3"/><path d="M22 12l-4.6 4.6a2 2 0 01-2.8 0l-5.2-5.2a2 2 0 010-2.8L14 4"/></svg>
            <span class="btn-label">Highlight</span>
          </button>
          <button onclick={() => fmt("code")} title="Inline code (`code`)" aria-label="Inline code">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
            <span class="btn-label">Code</span>
          </button>
          <button onclick={() => fmt("link")} title="Insert link (Ctrl+K)" aria-label="Insert link">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 007.54.54l3-3a5 5 0 00-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 00-7.54-.54l-3 3a5 5 0 007.07 7.07l1.71-1.71"/></svg>
            <span class="btn-label">Link</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => fmt("h1")} title="Heading 1 (# )" aria-label="Heading 1">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M17 12l3-2v8"/></svg>
            <span class="btn-label">H1</span>
          </button>
          <button onclick={() => fmt("h2")} title="Heading 2 (## )" aria-label="Heading 2">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M21 18h-4c0-4 4-3 4-6 0-1.5-2-2.5-4-1"/></svg>
            <span class="btn-label">H2</span>
          </button>
          <button onclick={() => fmt("h3")} title="Heading 3 (### )" aria-label="Heading 3">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12h8"/><path d="M4 18V6"/><path d="M12 18V6"/><path d="M17.5 10.5c1.7-1 3.5 0 3.5 1.5a2 2 0 01-2 2"/><path d="M17 17.5c2 1.5 4 .3 4-1.5a2 2 0 00-2-2"/></svg>
            <span class="btn-label">H3</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => fmt("ul")} title="Bulleted list (- )" aria-label="Bulleted list">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="9" y1="6" x2="20" y2="6"/><line x1="9" y1="12" x2="20" y2="12"/><line x1="9" y1="18" x2="20" y2="18"/><circle cx="5" cy="6" r="1" fill="currentColor"/><circle cx="5" cy="12" r="1" fill="currentColor"/><circle cx="5" cy="18" r="1" fill="currentColor"/></svg>
            <span class="btn-label">Bullets</span>
          </button>
          <button onclick={() => fmt("ol")} title="Numbered list (1. )" aria-label="Numbered list">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="10" y1="6" x2="21" y2="6"/><line x1="10" y1="12" x2="21" y2="12"/><line x1="10" y1="18" x2="21" y2="18"/><path d="M4 6h1v4"/><path d="M4 10h2"/><path d="M6 18H4c0-1 2-2 2-3s-1-1.5-2-1"/></svg>
            <span class="btn-label">Numbered</span>
          </button>
          <button onclick={() => fmt("task")} title="Task checkbox (- [ ] )" aria-label="Task list">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><polyline points="8 12 11 15 16 9"/></svg>
            <span class="btn-label">Task</span>
          </button>
          <button onclick={() => fmt("quote")} title="Blockquote (> )" aria-label="Blockquote">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M4 19c3-3 4-6 4-9s-1.5-4-4-4"/><path d="M14 19c3-3 4-6 4-9s-1.5-4-4-4"/></svg>
            <span class="btn-label">Quote</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => onopenFind?.()} title="Find & Replace (Ctrl+F)" aria-label="Find and Replace">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
            <span class="btn-label">Find</span>
          </button>
        </div>

      {:else if activeTab === "insert"}
        <div class="ribbon-group">
          <button onclick={() => fmt("codeblock")} title="Insert fenced code block (```)" aria-label="Code block">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><polyline points="9 9 6 12 9 15"/><polyline points="15 9 18 12 15 15"/></svg>
            <span class="btn-label">Code Block</span>
          </button>
          <button onclick={() => fmt("table")} title="Insert quick Markdown table" aria-label="Quick Table">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="3" y1="9" x2="21" y2="9"/><line x1="3" y1="15" x2="21" y2="15"/><line x1="12" y1="3" x2="12" y2="21"/></svg>
            <span class="btn-label">Table</span>
          </button>
          <button onclick={() => onopenTableEditor?.()} title="Visual Table Editor" aria-label="Visual Table Editor">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="14" height="14" rx="2"/><line x1="3" y1="8" x2="17" y2="8"/><line x1="10" y1="3" x2="10" y2="17"/><path d="M19 14v6"/><path d="M16 17h6"/></svg>
            <span class="btn-label">Table UI</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => fmt("callout")} title="Insert Callout (> [!NOTE])" aria-label="Insert Callout">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 01-2 2H7l-4 4V5a2 2 0 012-2h14a2 2 0 012 2z"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="15" x2="12.01" y2="15"/></svg>
            <span class="btn-label">Callout</span>
          </button>
          <button onclick={() => fmt("math")} title="Insert KaTeX Math Block ($$)" aria-label="Math Block">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 5H7l5 7-5 7h11"/></svg>
            <span class="btn-label">Math</span>
          </button>
          <button onclick={() => fmt("mermaid")} title="Insert Mermaid Diagram" aria-label="Mermaid Diagram">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="7" height="5" rx="1"/><rect x="15" y="3" width="7" height="5" rx="1"/><rect x="8.5" y="16" width="7" height="5" rx="1"/><path d="M5.5 8v3h13V8"/><path d="M12 11v5"/></svg>
            <span class="btn-label">Mermaid</span>
          </button>
          <button onclick={() => fmt("toc")} title="Insert Table of Contents ([[TOC]])" aria-label="Table of Contents">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="4" y1="6" x2="14" y2="6"/><line x1="7" y1="12" x2="18" y2="12"/><line x1="7" y1="18" x2="16" y2="18"/></svg>
            <span class="btn-label">TOC</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => fmt("image")} title="Insert image" aria-label="Insert image">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
            <span class="btn-label">Image</span>
          </button>
          <button onclick={() => fmt("hr")} title="Insert horizontal divider (---)" aria-label="Divider">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="3" y1="12" x2="21" y2="12"/></svg>
            <span class="btn-label">Divider</span>
          </button>
          <button onclick={() => fmt("sup")} title="Superscript (^text^)" aria-label="Superscript">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19l8-8"/><path d="M12 19l-8-8"/><path d="M17 6h3c0 2-3 2-3 4h3"/></svg>
            <span class="btn-label">Super</span>
          </button>
          <button onclick={() => fmt("sub")} title="Subscript (~text~)" aria-label="Subscript">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 15l8-8"/><path d="M12 15l-8-8"/><path d="M17 16h3c0 2-3 2-3 4h3"/></svg>
            <span class="btn-label">Sub</span>
          </button>
        </div>

      {:else if activeTab === "view"}
        <div class="ribbon-group">
          <button class:active={viewMode === "editor"} onclick={() => onsetViewMode?.({ mode: "editor" })} title="Editor only" aria-label="Editor only">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 3a2.83 2.83 0 114 4L7.5 20.5 2 22l1.5-5.5L17 3z"/></svg>
            <span class="btn-label">Editor</span>
          </button>
          <button class:active={viewMode === "split"} onclick={() => onsetViewMode?.({ mode: "split" })} title="Split view (Ctrl+E)" aria-label="Split view">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="12" y1="3" x2="12" y2="21"/></svg>
            <span class="btn-label">Split</span>
          </button>
          <button class:active={viewMode === "preview"} onclick={() => onsetViewMode?.({ mode: "preview" })} title="Preview only" aria-label="Preview only">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
            <span class="btn-label">Preview</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button class:active={scrollSync} onclick={() => ontoggleScrollSync?.()} title="Enable or disable live editor/preview scroll sync" aria-pressed={scrollSync} aria-label="Scroll Sync">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 1 21 5 17 9"/><path d="M3 11V9a4 4 0 014-4h14"/><polyline points="7 23 3 19 7 15"/><path d="M21 13v2a4 4 0 01-4 4H3"/></svg>
            <span class="btn-label">Scroll Sync</span>
          </button>
          <button class:active={typewriterMode} onclick={() => ontoggleTypewriter?.()} title="Typewriter scrolling (center cursor line)" aria-label="Typewriter scrolling">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="3" y1="12" x2="21" y2="12"/><polyline points="8 6 12 2 16 6"/><polyline points="8 18 12 22 16 18"/></svg>
            <span class="btn-label">Typewriter</span>
          </button>
          <button class:active={focusMode} onclick={() => ontoggleFocusMode?.()} title="Focus mode (dim inactive paragraphs)" aria-label="Focus mode">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M3 7V5a2 2 0 012-2h2"/><path d="M17 3h2a2 2 0 012 2v2"/><path d="M21 17v2a2 2 0 01-2 2h-2"/><path d="M7 21H5a2 2 0 01-2-2v-2"/></svg>
            <span class="btn-label">Focus</span>
          </button>
          <button class:active={zenMode} onclick={() => ontoggleZenMode?.()} title="Zen Mode (F11)" aria-label="Zen mode">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 3 21 3 21 9"/><polyline points="9 21 3 21 3 15"/><line x1="21" y1="3" x2="14" y2="10"/><line x1="3" y1="21" x2="10" y2="14"/></svg>
            <span class="btn-label">Zen</span>
          </button>
          <button class:active={ribbonLabels} onclick={() => ontoggleRibbonLabels?.()} title="Show or hide names below ribbon icons" aria-pressed={ribbonLabels} aria-label="Icon labels">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="7" height="7" rx="1"/><rect x="14" y="4" width="7" height="7" rx="1"/><line x1="3" y1="16" x2="10" y2="16"/><line x1="14" y1="16" x2="21" y2="16"/><line x1="3" y1="20" x2="8" y2="20"/><line x1="14" y1="20" x2="19" y2="20"/></svg>
            <span class="btn-label">Labels</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button class:active={sidebarVisible} onclick={() => ontoggleSidebar?.()} title="Toggle file explorer sidebar (Ctrl+\)" aria-label="Sidebar">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
            <span class="btn-label">Explorer</span>
          </button>
          <button class:active={showOutline} onclick={() => ontoggleOutline?.()} title="Toggle headings outline" aria-label="Outline">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="12" x2="15" y2="12"/><line x1="3" y1="18" x2="18" y2="18"/></svg>
            <span class="btn-label">Outline</span>
          </button>
          <button class:active={showKnowledge} onclick={() => ontoggleKnowledge?.()} title="Backlinks & Tags" aria-label="Backlinks and Tags">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M20.59 13.41l-7.17 7.17a2 2 0 01-2.83 0L2 12V2h10l8.59 8.59a2 2 0 010 2.82z"/><line x1="7" y1="7" x2="7.01" y2="7"/></svg>
            <span class="btn-label">Backlinks</span>
          </button>
          <button class:active={hasSplitPane} onclick={() => ontoggleSplitPane?.()} title="Side-by-side second file pane" aria-label="Dual File Pane">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="12" y1="4" x2="12" y2="20"/><line x1="6" y1="9" x2="9" y2="9"/><line x1="15" y1="9" x2="18" y2="9"/></svg>
            <span class="btn-label">Dual Pane</span>
          </button>
        </div>

      {:else if activeTab === "tools"}
        <div class="ribbon-group">
          <button onclick={() => onopenFind?.()} title="Find & Replace (Ctrl+F)" aria-label="Find">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
            <span class="btn-label">Find</span>
          </button>
          <button onclick={() => onopenFindInFolder?.()} title="Search across workspace folder (Ctrl+Shift+F)" aria-label="Search Folder">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/><circle cx="14" cy="14" r="3"/><line x1="16.2" y1="16.2" x2="18" y2="18"/></svg>
            <span class="btn-label">Search Dir</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => onopenGit?.()} title="Git status, diff & commit" aria-label="Git">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><path d="M6 9v6"/><path d="M18 9c0 4-4 5-12 5"/></svg>
            <span class="btn-label">Git</span>
          </button>
          <button onclick={() => onopenHistory?.()} title="Snapshots & version history" aria-label="History">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15 15"/></svg>
            <span class="btn-label">History</span>
          </button>
          <button onclick={() => onopenUndoTimeline?.()} title="Visual undo timeline" aria-label="Undo Timeline">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v6h6"/><path d="M21 17a9 9 0 00-9-9 9 9 0 00-6 2.3L3 13"/></svg>
            <span class="btn-label">Undo</span>
          </button>
          <button onclick={() => onopenTrash?.()} title="Recover deleted files from Trash" aria-label="Trash">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6"/></svg>
            <span class="btn-label">Trash</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => onopenGraph?.()} title="Knowledge graph of wiki-links" aria-label="Knowledge Graph">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="12" r="3"/><circle cx="18" cy="6" r="3"/><circle cx="18" cy="18" r="3"/><line x1="8.7" y1="10.7" x2="15.3" y2="7.3"/><line x1="8.7" y1="13.3" x2="15.3" y2="16.7"/></svg>
            <span class="btn-label">Graph</span>
          </button>
          <button onclick={() => onopenCalendar?.()} title="Daily notes calendar" aria-label="Daily Notes">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="18" rx="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/></svg>
            <span class="btn-label">Daily</span>
          </button>
          <button onclick={() => onopenStats?.()} title="Word goals, readability & Pomodoro timer" aria-label="Writing Stats">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
            <span class="btn-label">Stats</span>
          </button>
          <button onclick={() => onopenAi?.()} title="AI writing assistant" aria-label="AI Assistant">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 4.6L18.5 9.5l-4.6 1.9L12 16l-1.9-4.6L5.5 9.5l4.6-1.9z"/></svg>
            <span class="btn-label">AI</span>
          </button>
          <button onclick={() => onopenEncrypt?.()} title="Encrypt note with AES-256-GCM" aria-label="Encrypt Note">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0110 0v4"/></svg>
            <span class="btn-label">Encrypt</span>
          </button>
          <button onclick={() => onopenPlugins?.()} title="Plugins & automation hooks" aria-label="Plugins">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 000 1.4l1.6 1.6a1 1 0 001.4 0l3.77-3.77a6 6 0 01-7.94 7.94l-6.91 6.91a2.12 2.12 0 01-3-3l6.91-6.91a6 6 0 017.94-7.94l-3.76 3.76z"/></svg>
            <span class="btn-label">Plugins</span>
          </button>
        </div>

      {:else if activeTab === "export"}
        <div class="ribbon-group">
          <button class="primary-action" onclick={() => onprintPdf?.()} title="Print or Save as PDF" aria-label="Print or Save PDF">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 01-2-2v-5a2 2 0 012-2h16a2 2 0 012 2v5a2 2 0 01-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg>
            <span class="btn-label">Print / PDF</span>
          </button>
          <button onclick={() => onexportHtml?.()} title="Export standalone styled HTML file" aria-label="Export HTML">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
            <span class="btn-label">Export HTML</span>
          </button>
          <button onclick={() => oncopyHtml?.()} title="Copy rendered HTML to clipboard" aria-label="Copy HTML">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"/></svg>
            <span class="btn-label">Copy HTML</span>
          </button>
        </div>

        <div class="group-sep"></div>

        <div class="ribbon-group">
          <button onclick={() => onstartPresentation?.()} title="Presentation mode (slides)" aria-label="Presentation Slides">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/><polygon points="10 7 15 10 10 13 10 7" fill="currentColor" stroke="none"/></svg>
            <span class="btn-label">Slides</span>
          </button>
          <button onclick={() => onopenTemplates?.()} title="Create document from template" aria-label="Templates">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M9 21V9"/></svg>
            <span class="btn-label">Templates</span>
          </button>
        </div>

      {:else if activeTab === "help"}
        <div class="ribbon-group">
          <button class="primary-action" onclick={() => onopenAbout?.()} title="About Tildex — App details, creator credit & contact" aria-label="About Tildex">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>
            <span class="btn-label">About</span>
          </button>
          <button onclick={() => onopenUserGuide?.()} title="Open Tildex User Guide (full manual)" aria-label="User Guide">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 016.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 014 19.5v-15A2.5 2.5 0 016.5 2z"/><line x1="8" y1="7" x2="16" y2="7"/><line x1="8" y1="11" x2="14" y2="11"/></svg>
            <span class="btn-label">User Guide</span>
          </button>
          <button onclick={() => onopenSampleMarkdown?.()} title="Open Sample Markdown Showcase (all formatting & embeds for learning)" aria-label="Sample Markdown">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
            <span class="btn-label">Sample MD</span>
          </button>
          <button onclick={() => onopenWelcome?.()} title="Open interactive Welcome & Feature Tour" aria-label="Welcome Tour">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 3h6a4 4 0 014 4v14a3 3 0 00-3-3H2z"/><path d="M22 3h-6a4 4 0 00-4 4v14a3 3 0 013-3h7z"/></svg>
            <span class="btn-label">Welcome</span>
          </button>
          <button onclick={() => onopenPalette?.()} title="Open Command Palette (Ctrl+Shift+P)" aria-label="Command Palette">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
            <span class="btn-label">Palette</span>
          </button>
          <button onclick={() => onopenSettings?.()} title="Open Settings (Ctrl+Shift+,)" aria-label="Settings">
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06A1.65 1.65 0 0019.4 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z"/></svg>
            <span class="btn-label">Settings</span>
          </button>
        </div>

        <div class="group-sep"></div>
        <div class="help-credit">
          <span>Made with ❤️ by <strong>Mritunjay Pandey</strong> · </span>
          <span class="help-file">{fileName}</span>
        </div>
      {/if}
    </div>
  {/if}
</header>

<style>
  .ribbon-shell {
    display: flex;
    flex-direction: column;
    background: var(--color-toolbar-bg);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
    user-select: none;
  }

  .title-bar {
    display: flex;
    align-items: center;
    height: 32px;
    padding: 0 0 0 8px;
    background: var(--color-bg);
    border-bottom: 1px solid var(--color-border-subtle, var(--color-border));
    gap: 6px;
  }

  .title-left {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-shrink: 0;
  }

  .app-brand {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    margin-right: 4px;
  }

  .title-qat-btn {
    padding: 3px 6px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 5px;
    cursor: pointer;
    color: var(--color-toolbar-text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-height: 24px;
    min-width: 24px;
  }

  .title-qat-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .title-qat-btn.dirty {
    color: var(--color-dirty);
  }

  .title-drag {
    flex: 1;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    min-width: 60px;
    overflow: hidden;
  }

  .title-doc {
    font-size: 12px;
    font-weight: 500;
    color: var(--color-text-secondary);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .window-controls {
    display: flex;
    align-items: stretch;
    height: 100%;
    flex-shrink: 0;
  }

  .win-btn {
    width: 42px;
    height: 100%;
    background: transparent;
    border: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.1s, color 0.1s;
  }

  .win-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .win-btn.close:hover {
    background: #e81123;
    color: #ffffff;
  }

  .ribbon-tabs-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 10px 0;
    border-bottom: 1px solid var(--color-border-subtle, var(--color-border));
    min-height: 31px;
    overflow-x: auto;
  }

  .quick-access,
  .quick-right {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-shrink: 0;
  }

  .tab-sep {
    width: 1px;
    height: 16px;
    background: var(--color-border);
    margin: 0 2px;
    flex-shrink: 0;
  }

  .tab-strip {
    display: flex;
    align-items: stretch;
    gap: 2px;
  }

  .ribbon-tab {
    padding: 5px 11px 6px;
    background: transparent;
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 5px 5px 0 0;
    cursor: pointer;
    font-size: 12px;
    font-weight: 500;
    color: var(--color-text-secondary, var(--color-toolbar-text));
    transition: color 0.12s, background 0.12s, border-color 0.12s;
  }

  .ribbon-tab:hover {
    color: var(--color-text);
    background: var(--color-toolbar-hover);
  }

  .ribbon-tab.active {
    color: var(--color-accent);
    background: var(--color-surface);
    border-bottom-color: var(--color-accent);
    font-weight: 600;
  }

  .tab-spacer {
    flex: 1;
    min-width: 8px;
  }

  .view-pill {
    display: inline-flex;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 6px;
    padding: 1px;
    gap: 1px;
  }

  .view-pill button {
    padding: 2px 7px;
    font-size: 11px;
    min-height: 20px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
  }

  .view-pill button.active {
    background: var(--color-accent);
    color: #fff;
    font-weight: 600;
  }

  .pill-toggle {
    padding: 3px 8px;
    font-size: 11px;
    font-weight: 500;
    border-radius: 6px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    color: var(--color-muted);
    cursor: pointer;
    min-height: 24px;
  }

  .pill-toggle.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    border-color: color-mix(in srgb, var(--color-accent) 45%, var(--color-border));
    font-weight: 600;
  }

  .icon-btn {
    padding: 3px 6px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 5px;
    cursor: pointer;
    color: var(--color-toolbar-text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    min-height: 24px;
    min-width: 24px;
  }

  .icon-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .icon-btn.active {
    color: var(--color-accent);
    background: var(--color-accent-subtle);
  }

  .icon-btn.dirty {
    color: var(--color-dirty);
  }

  .dirty-dot {
    font-size: 13px;
    line-height: 1;
  }

  .ribbon-panel {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 12px;
    background: var(--color-surface);
    overflow-x: auto;
    min-height: 36px;
  }

  .ribbon-panel.with-labels {
    padding: 5px 12px;
    min-height: 52px;
  }

  .ribbon-group {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-shrink: 0;
  }

  .group-sep {
    width: 1px;
    height: 20px;
    background: var(--color-border);
    margin: 0 3px;
    flex-shrink: 0;
  }

  .ribbon-panel.with-labels .group-sep {
    height: 32px;
  }

  .ribbon-panel button {
    padding: 4px 6px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 6px;
    cursor: pointer;
    font-size: 11px;
    font-weight: 500;
    color: var(--color-toolbar-text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    white-space: nowrap;
    min-width: 28px;
    min-height: 28px;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
  }

  .ribbon-panel .btn-label {
    display: none;
  }

  .ribbon-panel.with-labels button {
    flex-direction: column;
    min-width: 48px;
    min-height: 44px;
    padding: 5px 8px 4px;
    gap: 3px;
  }

  .ribbon-panel.with-labels .btn-label {
    display: block;
    font-size: 10px;
    line-height: 1.1;
    letter-spacing: 0.01em;
  }

  .ribbon-panel button:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
    border-color: var(--color-border);
  }

  .ribbon-panel button.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    border-color: color-mix(in srgb, var(--color-accent) 40%, var(--color-border));
    font-weight: 600;
  }

  .ribbon-panel button.primary-action {
    background: var(--color-accent);
    color: #fff;
    border-color: transparent;
    font-weight: 600;
  }

  .ribbon-panel button.primary-action:hover {
    background: var(--color-accent-hover);
    color: #fff;
  }

  .help-credit {
    font-size: 11.5px;
    color: var(--color-text-secondary);
    white-space: nowrap;
  }

  .help-file {
    color: var(--color-muted);
  }
</style>
