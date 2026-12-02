<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { ViewMode } from "../stores/settings";

  type OverflowMenu = "insert" | "export" | "tools" | "help" | null;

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
    inspectorOpen?: boolean;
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
    onexportDocx?: () => void;
    onexportEpub?: () => void;
    onexportLatex?: () => void;
    onexportStaticSite?: () => void;
    onprintPdf?: () => void;
    ontoggleSidebar?: () => void;
    onsetViewMode?: (detail: { mode: ViewMode }) => void;
    ontoggleScrollSync?: () => void;
    ontoggleFocusMode?: () => void;
    ontoggleTypewriter?: () => void;
    ontoggleZenMode?: () => void;
    ontoggleInspector?: () => void;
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
    focusMode = false,
    typewriterMode = false,
    zenMode = false,
    sidebarVisible = true,
    inspectorOpen = false,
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
    onexportDocx,
    onexportEpub,
    onexportLatex,
    onexportStaticSite,
    onprintPdf,
    ontoggleSidebar,
    onsetViewMode,
    ontoggleScrollSync,
    ontoggleFocusMode,
    ontoggleTypewriter,
    ontoggleZenMode,
    ontoggleInspector,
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

  let openMenu = $state<OverflowMenu>(null);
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

  function toggleMenu(menu: OverflowMenu, e: MouseEvent) {
    e.stopPropagation();
    openMenu = openMenu === menu ? null : menu;
  }

  function runAction(fn?: () => void) {
    openMenu = null;
    fn?.();
  }

  function fmt(type: string) {
    openMenu = null;
    onformat?.({ type });
  }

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

<svelte:window
  onclick={() => { openMenu = null; }}
  onkeydown={(e) => { if (e.key === "Escape" && openMenu) openMenu = null; }}
/>

<header class="ribbon-shell toolbar" aria-label="Title bar and editor toolbar">
  <!-- Title Bar: Quick Save, Undo, Redo + Window Controls -->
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
      <button type="button" class="title-qat-btn" onclick={() => onundo?.()} title="Undo (Ctrl+Z)" aria-label="Undo">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7v6h6"/><path d="M21 17a9 9 0 00-9-9 9 9 0 00-6 2.3L3 13"/></svg>
      </button>
      <button type="button" class="title-qat-btn" onclick={() => onredo?.()} title="Redo (Ctrl+Y)" aria-label="Redo">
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

  <!-- Streamlined Compact Action Bar -->
  <div class="action-bar">
    <div class="bar-group">
      <button type="button" class="tb-btn" class:active={sidebarVisible} onclick={() => ontoggleSidebar?.()} title="Toggle Explorer Sidebar (Ctrl+\)" aria-label="Toggle sidebar">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => onnewFile?.()} title="New Note (Ctrl+N)" aria-label="New file">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="12" y1="18" x2="12" y2="12"/><line x1="9" y1="15" x2="15" y2="15"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => onopenFile?.()} title="Open File (Ctrl+O)" aria-label="Open file">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => onopenFind?.()} title="Find & Replace (Ctrl+F)" aria-label="Find">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
      </button>
    </div>

    <div class="sep"></div>

    <div class="bar-group">
      <button type="button" class="tb-btn fmt-txt" onclick={() => fmt("bold")} title="Bold (Ctrl+B)" aria-label="Bold"><strong>B</strong></button>
      <button type="button" class="tb-btn fmt-txt" onclick={() => fmt("italic")} title="Italic (Ctrl+I)" aria-label="Italic"><em>I</em></button>
      <button type="button" class="tb-btn fmt-txt" onclick={() => fmt("code")} title="Inline Code (Ctrl+`)" aria-label="Inline code"><code>`</code></button>
      <button type="button" class="tb-btn" onclick={() => fmt("link")} title="Insert Link (Ctrl+K)" aria-label="Link">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 007.54.54l3-3a5 5 0 00-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 00-7.54-.54l-3 3a5 5 0 007.07 7.07l1.71-1.71"/></svg>
      </button>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "insert"} onclick={(e) => toggleMenu("insert", e)} aria-expanded={openMenu === "insert"}>
          Insert <span class="caret">▾</span>
        </button>
        {#if openMenu === "insert"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            <button type="button" onclick={() => fmt("h1")}>Heading 1</button>
            <button type="button" onclick={() => fmt("h2")}>Heading 2</button>
            <button type="button" onclick={() => fmt("h3")}>Heading 3</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => fmt("ul")}>Bullet List</button>
            <button type="button" onclick={() => fmt("ol")}>Numbered List</button>
            <button type="button" onclick={() => fmt("task")}>Task Checkbox</button>
            <button type="button" onclick={() => fmt("quote")}>Blockquote</button>
            <button type="button" onclick={() => fmt("callout")}>GitHub Callout</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => fmt("codeblock")}>Code Block</button>
            <button type="button" onclick={() => fmt("math")}>KaTeX Math Block</button>
            <button type="button" onclick={() => fmt("mermaid")}>Mermaid Diagram</button>
            <button type="button" onclick={() => runAction(onopenTableEditor)}>Visual Table Editor…</button>
            <button type="button" onclick={() => fmt("toc")}>Table of Contents</button>
            <button type="button" onclick={() => fmt("hr")}>Horizontal Rule</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(onopenTemplates)}>New from Template…</button>
          </div>
        {/if}
      </div>
    </div>

    <div class="spacer"></div>

    <div class="bar-group">
      <div class="view-pill" role="group" aria-label="View mode">
        <button type="button" class:active={viewMode === "editor"} onclick={() => onsetViewMode?.({ mode: "editor" })} title="Editor only">Edit</button>
        <button type="button" class:active={viewMode === "split"} onclick={() => onsetViewMode?.({ mode: "split" })} title="Split view (Ctrl+E)">Split</button>
        <button type="button" class:active={viewMode === "preview"} onclick={() => onsetViewMode?.({ mode: "preview" })} title="Preview only">Preview</button>
      </div>

      <button
        type="button"
        class="tb-pill"
        class:active={scrollSync}
        onclick={() => ontoggleScrollSync?.()}
        title="Toggle editor & preview scroll synchronization"
        aria-pressed={scrollSync}
      >
        Sync
      </button>

      <button
        type="button"
        class="tb-pill"
        class:active={inspectorOpen}
        onclick={() => ontoggleInspector?.()}
        title="Toggle Right Inspector (Outline, Backlinks, Git, History, Stats)"
        aria-pressed={inspectorOpen}
      >
        Inspector
      </button>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "export"} onclick={(e) => toggleMenu("export", e)} aria-expanded={openMenu === "export"}>
          Export <span class="caret">▾</span>
        </button>
        {#if openMenu === "export"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown align-right" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            <button type="button" onclick={() => runAction(onprintPdf)}>Print / Save as PDF…</button>
            <button type="button" onclick={() => runAction(onexportHtml)}>Export Standalone HTML…</button>
            <button type="button" onclick={() => runAction(oncopyHtml)}>Copy Rendered HTML</button>
            <button type="button" onclick={() => runAction(onsaveFileAs)}>Save As…</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(onexportDocx)}>Word Document (.docx)…</button>
            <button type="button" onclick={() => runAction(onexportEpub)}>EPUB E-Book (.epub)…</button>
            <button type="button" onclick={() => runAction(onexportLatex)}>LaTeX Source (.tex)…</button>
            <button type="button" onclick={() => runAction(onexportStaticSite)}>Publish Static Site…</button>
          </div>
        {/if}
      </div>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "tools"} onclick={(e) => toggleMenu("tools", e)} aria-expanded={openMenu === "tools"}>
          Tools <span class="caret">▾</span>
        </button>
        {#if openMenu === "tools"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown align-right" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            <button type="button" onclick={() => runAction(onstartPresentation)}>Presentation Slides</button>
            <button type="button" onclick={() => runAction(onopenFindInFolder)}>Search in Folder…</button>
            <button type="button" onclick={() => runAction(ontoggleSplitPane)}>{hasSplitPane ? "Close Split Pane" : "Open Secondary File Pane"}</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(onopenGit)}>Git Source Control…</button>
            <button type="button" onclick={() => runAction(onopenHistory)}>Version History & Diff…</button>
            <button type="button" onclick={() => runAction(onopenUndoTimeline)}>Undo Timeline…</button>
            <button type="button" onclick={() => runAction(onopenGraph)}>Knowledge Graph…</button>
            <button type="button" onclick={() => runAction(onopenCalendar)}>Daily Notes Calendar…</button>
            <button type="button" onclick={() => runAction(onopenStats)}>Writing Stats & Pomodoro…</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(ontoggleFocusMode)}>{focusMode ? "✓ Focus Mode" : "Focus Mode"}</button>
            <button type="button" onclick={() => runAction(ontoggleTypewriter)}>{typewriterMode ? "✓ Typewriter Mode" : "Typewriter Mode"}</button>
            <button type="button" onclick={() => runAction(ontoggleZenMode)}>{zenMode ? "✓ Zen Mode (F11)" : "Zen Mode (F11)"}</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(onopenAi)}>AI Writing Assistant…</button>
            <button type="button" onclick={() => runAction(onopenEncrypt)}>Encrypt / Decrypt Buffer…</button>
            <button type="button" onclick={() => runAction(onopenPlugins)}>Plugins & Hooks…</button>
            <button type="button" onclick={() => runAction(onopenTrash)}>Trash & Restore…</button>
          </div>
        {/if}
      </div>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "help"} onclick={(e) => toggleMenu("help", e)} aria-expanded={openMenu === "help"}>
          Help <span class="caret">▾</span>
        </button>
        {#if openMenu === "help"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown align-right" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            <button type="button" onclick={() => runAction(onopenSampleMarkdown)}>Sample Showcase.md</button>
            <button type="button" onclick={() => runAction(onopenUserGuide)}>Tildex User Guide</button>
            <button type="button" onclick={() => runAction(onopenWelcome)}>Interactive Welcome Tour</button>
            <div class="dd-sep"></div>
            <button type="button" onclick={() => runAction(onopenAbout)}>About Tildex & Updates</button>
            <div class="dd-footer">Made with ❤️ by Mritunjay Pandey</div>
          </div>
        {/if}
      </div>

      <button type="button" class="tb-btn" onclick={() => onopenPalette?.()} title="Command Palette (Ctrl+Shift+P)" aria-label="Command palette">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => onopenSettings?.()} title="Settings (Ctrl+Shift+,)" aria-label="Settings">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 010-2.83 2 2 0 012.83 0l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 0 2 2 0 010 2.83l-.06.06A1.65 1.65 0 0019.4 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z"/></svg>
      </button>
    </div>
  </div>
</header>

<style>
  .ribbon-shell {
    display: flex;
    flex-direction: column;
    background: var(--color-toolbar-bg);
    border-bottom: 1px solid var(--color-border);
    flex-shrink: 0;
    user-select: none;
    position: relative;
    z-index: 40;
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
    transition: background 0.12s, color 0.12s;
  }

  .title-qat-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .title-qat-btn.dirty {
    color: var(--color-dirty);
  }

  .dirty-dot {
    font-size: 13px;
    line-height: 1;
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

  .action-bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    padding: 4px 10px;
    min-height: 36px;
    background: var(--color-toolbar-bg);
    overflow: visible;
  }

  .bar-group {
    display: flex;
    align-items: center;
    gap: 3px;
    flex-shrink: 0;
  }

  .sep {
    width: 1px;
    height: 18px;
    background: var(--color-border);
    margin: 0 2px;
    flex-shrink: 0;
  }

  .spacer {
    flex: 1;
    min-width: 8px;
  }

  .tb-btn, .tb-menu-btn, .tb-pill {
    padding: 4px 7px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 5px;
    color: var(--color-toolbar-text);
    cursor: pointer;
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    min-height: 26px;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
  }

  .fmt-txt {
    min-width: 26px;
    font-size: 12.5px;
  }

  .tb-btn:hover, .tb-menu-btn:hover, .tb-pill:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .tb-btn.active, .tb-menu-btn.active, .tb-pill.active {
    background: var(--color-toolbar-active);
    color: var(--color-accent);
    border-color: color-mix(in srgb, var(--color-accent) 40%, transparent);
  }

  .caret {
    font-size: 10px;
    opacity: 0.7;
  }

  .view-pill {
    display: inline-flex;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 6px;
    padding: 2px;
    gap: 1px;
  }

  .view-pill button {
    padding: 2px 8px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--color-text-secondary);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
  }

  .view-pill button.active {
    background: var(--color-accent);
    color: #fff;
  }

  .menu-wrap {
    position: relative;
  }

  .dropdown {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    min-width: 200px;
    max-height: 75vh;
    overflow-y: auto;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 4px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
    z-index: 250;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .dropdown.align-right {
    left: auto;
    right: 0;
  }

  .dropdown button {
    text-align: left;
    padding: 6px 10px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--color-text);
    font-size: 12px;
    cursor: pointer;
  }

  .dropdown button:hover {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }

  .dd-sep {
    height: 1px;
    background: var(--color-border);
    margin: 3px 4px;
  }

  .dd-footer {
    padding: 5px 10px 4px;
    font-size: 11px;
    color: var(--color-muted);
  }
</style>
