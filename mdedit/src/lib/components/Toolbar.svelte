<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import type { ViewMode } from "../stores/settings";
  import type { ActiveFormats } from "../editor/format";

  type OverflowMenu = "file" | "heading" | "insert" | "export" | "tools" | "help" | null;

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
    autoSave?: boolean;
    recentFiles?: string[];
    activeFormats?: ActiveFormats | null;
    onformat?: (detail: { type: string }) => void;
    onundo?: () => void;
    onredo?: () => void;
    onnewFile?: () => void;
    onopenTemplates?: () => void;
    onopenFile?: () => void;
    onopenFolder?: () => void;
    onopenRecent?: (path: string) => void;
    onsaveFile?: () => void;
    onsaveFileAs?: () => void;
    ontoggleAutoSave?: () => void;
    oncloseTab?: () => void;
    onexitApp?: () => void;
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
    onopenShortcuts?: () => void;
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
    autoSave = false,
    recentFiles = [],
    activeFormats = null,
    onformat,
    onundo,
    onredo,
    onnewFile,
    onopenTemplates,
    onopenFile,
    onopenFolder,
    onopenRecent,
    onsaveFile,
    onsaveFileAs,
    ontoggleAutoSave,
    oncloseTab,
    onexitApp,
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
    onopenShortcuts,
    onopenWelcome,
    onopenSampleMarkdown,
    onopenUserGuide,
    onopenAbout,
  }: Props = $props();

  let openMenu = $state<OverflowMenu>(null);
  let showRecentSub = $state(false);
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
    if (openMenu === menu) {
      openMenu = null;
      showRecentSub = false;
    } else {
      openMenu = menu;
      showRecentSub = false;
    }
  }

  function runAction(fn?: () => void) {
    openMenu = null;
    showRecentSub = false;
    fn?.();
  }

  function fmt(type: string) {
    openMenu = null;
    showRecentSub = false;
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
    if (onexitApp) {
      onexitApp();
    } else {
      try { getCurrentWindow().close(); } catch {}
    }
  }
</script>

<svelte:window
  onclick={() => { openMenu = null; showRecentSub = false; }}
  onkeydown={(e) => { if (e.key === "Escape" && openMenu) { openMenu = null; showRecentSub = false; } }}
/>

{#snippet menuSvg(icon: string)}
  <span class="dd-icon" aria-hidden="true">
    {#if icon === "file"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
    {:else if icon === "template"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M9 21V9"/></svg>
    {:else if icon === "folder"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
    {:else if icon === "clock"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>
    {:else if icon === "save"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 21H5a2 2 0 01-2-2V5a2 2 0 012-2h11l5 5v11a2 2 0 01-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></svg>
    {:else if icon === "check"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>
    {:else if icon === "print"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 6 2 18 2 18 9"/><path d="M6 18H4a2 2 0 01-2-2v-5a2 2 0 012-2h16a2 2 0 012 2v5a2 2 0 01-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg>
    {:else if icon === "close"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
    {:else if icon === "exit"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 21H5a2 2 0 01-2-2V5a2 2 0 012-2h4"/><polyline points="16 17 21 12 16 7"/><line x1="21" y1="12" x2="9" y2="12"/></svg>
    {:else if icon === "heading"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 4v16M18 4v16M6 12h12"/></svg>
    {:else if icon === "math"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 4H6l6 8-6 8h12"/></svg>
    {:else if icon === "diagram"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="6" height="5" rx="1"/><rect x="15" y="3" width="6" height="5" rx="1"/><rect x="9" y="16" width="6" height="5" rx="1"/><path d="M6 8v3h12V8M12 11v5"/></svg>
    {:else if icon === "callout"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>
    {:else if icon === "toc"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="11" y1="12" x2="21" y2="12"/><line x1="11" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="7" cy="12" r="1"/><circle cx="7" cy="18" r="1"/></svg>
    {:else if icon === "image"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><polyline points="21 15 16 10 5 21"/></svg>
    {:else if icon === "hr"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="3" y1="12" x2="21" y2="12"/></svg>
    {:else if icon === "export"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
    {:else if icon === "copy"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 01-2-2V4a2 2 0 012-2h9a2 2 0 012 2v1"/></svg>
    {:else if icon === "globe"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 010 20 15.3 15.3 0 010-20z"/></svg>
    {:else if icon === "slides"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/><polygon points="10 7 15 10 10 13 10 7" fill="currentColor" stroke="none"/></svg>
    {:else if icon === "split"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="12" y1="3" x2="12" y2="21"/></svg>
    {:else if icon === "git"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 009 9"/></svg>
    {:else if icon === "history"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 109-9 9.75 9.75 0 00-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/></svg>
    {:else if icon === "graph"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="6" cy="6" r="3"/><circle cx="18" cy="6" r="3"/><circle cx="12" cy="18" r="3"/><line x1="8.6" y1="7.5" x2="15.4" y2="6.5"/><line x1="7.5" y1="8.6" x2="10.8" y2="15.4"/><line x1="16.5" y1="8.6" x2="13.2" y2="15.4"/></svg>
    {:else if icon === "calendar"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="18" rx="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/></svg>
    {:else if icon === "stats"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
    {:else if icon === "eye"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/></svg>
    {:else if icon === "ai"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 4.6L18.5 9.5l-4.6 1.9L12 16l-1.9-4.6L5.5 9.5l4.6-1.9z"/></svg>
    {:else if icon === "lock"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0110 0v4"/></svg>
    {:else if icon === "plugin"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 000 1.4l1.6 1.6a1 1 0 001.4 0l3.77-3.77a6 6 0 01-7.94 7.94l-6.91 6.91a2.12 2.12 0 01-3-3l6.91-6.91a6 6 0 017.94-7.94l-3.76 3.76z"/></svg>
    {:else if icon === "trash"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6"/></svg>
    {:else if icon === "keyboard"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="6" width="20" height="12" rx="2"/><path d="M6 10h.01M10 10h.01M14 10h.01M18 10h.01M8 14h8"/></svg>
    {:else if icon === "book"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5A2.5 2.5 0 016.5 17H20"/><path d="M6.5 2H20v20H6.5A2.5 2.5 0 014 19.5v-15A2.5 2.5 0 016.5 2z"/></svg>
    {:else if icon === "star"}
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
    {/if}
  </span>
{/snippet}

{#snippet menuItem(label: string, icon: string, shortcut: string, action: () => void, active = false)}
  <button type="button" class="dd-item" onclick={action} role="menuitem">
    {@render menuSvg(icon)}
    <span class="dd-label">{label}</span>
    {#if active}
      <span class="dd-check" aria-hidden="true">✓</span>
    {/if}
    {#if shortcut}
      <span class="dd-shortcut">{shortcut}</span>
    {/if}
  </button>
{/snippet}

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

  <!-- Single-Row Compact Action Bar -->
  <div class="action-bar">
    <div class="bar-group">
      <!-- Dedicated File Menu -->
      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "file"} onclick={(e) => toggleMenu("file", e)} aria-expanded={openMenu === "file"}>
          File <span class="caret">▾</span>
        </button>
        {#if openMenu === "file"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown dd-wide" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("New Note", "file", "Ctrl+T", () => runAction(onnewFile))}
            {@render menuItem("New from Template…", "template", "", () => runAction(onopenTemplates))}
            {@render menuItem("Open File…", "file", "Ctrl+O", () => runAction(onopenFile))}
            {@render menuItem("Open Folder…", "folder", "", () => runAction(onopenFolder))}
            <button type="button" class="dd-item" onclick={(e) => { e.stopPropagation(); showRecentSub = !showRecentSub; }} role="menuitem">
              {@render menuSvg("clock")}
              <span class="dd-label">Recent Files ({recentFiles.length})</span>
              <span class="dd-shortcut">{showRecentSub ? "▾" : "▸"}</span>
            </button>
            {#if showRecentSub}
              <div class="dd-sub">
                {#if recentFiles.length === 0}
                  <div class="dd-empty">No recent files</div>
                {:else}
                  {#each recentFiles.slice(0, 8) as fp (fp)}
                    <button type="button" class="dd-sub-item" title={fp} onclick={() => runAction(() => onopenRecent?.(fp))}>
                      {fp.split(/[\\/]/).pop()}
                    </button>
                  {/each}
                {/if}
              </div>
            {/if}
            <div class="dd-sep"></div>
            {@render menuItem("Save", "save", "Ctrl+S", () => runAction(onsaveFile))}
            {@render menuItem("Save As…", "save", "Ctrl+Shift+S", () => runAction(onsaveFileAs))}
            {@render menuItem("Auto-Save", "check", "", () => { ontoggleAutoSave?.(); }, autoSave)}
            <div class="dd-sep"></div>
            {@render menuItem("Print / Save as PDF…", "print", "", () => runAction(onprintPdf))}
            {@render menuItem("Close Tab", "close", "Ctrl+W", () => runAction(oncloseTab))}
            {@render menuItem("Exit", "exit", "Alt+F4", () => runAction(winClose))}
          </div>
        {/if}
      </div>

      <button type="button" class="tb-btn" class:active={sidebarVisible} onclick={() => ontoggleSidebar?.()} title="Toggle Explorer Sidebar (Ctrl+\)" aria-label="Toggle sidebar">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/></svg>
      </button>
    </div>

    <div class="sep"></div>

    <!-- High-Frequency Formatting Buttons -->
    <div class="bar-group">
      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "heading" || (activeFormats?.heading ?? 0) > 0} onclick={(e) => toggleMenu("heading", e)} title="Headings" aria-expanded={openMenu === "heading"}>
          <strong>{activeFormats?.heading ? `H${activeFormats.heading}` : "H"}</strong> <span class="caret">▾</span>
        </button>
        {#if openMenu === "heading"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("Heading 1", activeFormats?.heading === 1 ? "check" : "heading", "# ", () => fmt("h1"))}
            {@render menuItem("Heading 2", activeFormats?.heading === 2 ? "check" : "heading", "## ", () => fmt("h2"))}
            {@render menuItem("Heading 3", activeFormats?.heading === 3 ? "check" : "heading", "### ", () => fmt("h3"))}
          </div>
        {/if}
      </div>

      <button type="button" class="tb-btn" class:active={!!activeFormats?.bold} aria-pressed={!!activeFormats?.bold} onclick={() => fmt("bold")} title="Bold (Ctrl+B)" aria-label="Bold">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4h8a4 4 0 014 4 4 4 0 01-4 4H6z"/><path d="M6 12h9a4 4 0 014 4 4 4 0 01-4 4H6z"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={!!activeFormats?.italic} aria-pressed={!!activeFormats?.italic} onclick={() => fmt("italic")} title="Italic (Ctrl+I)" aria-label="Italic">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="4" x2="10" y2="4"/><line x1="14" y1="20" x2="5" y2="20"/><line x1="15" y1="4" x2="9" y2="20"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={!!activeFormats?.strikethrough} aria-pressed={!!activeFormats?.strikethrough} onclick={() => fmt("strikethrough")} title="Strikethrough" aria-label="Strikethrough">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M16 4H9a3 3 0 00-2.83 4"/><path d="M14 12a4 4 0 010 8H6"/><line x1="4" y1="12" x2="20" y2="12"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={!!activeFormats?.highlight} aria-pressed={!!activeFormats?.highlight} onclick={() => fmt("highlight")} title="Highlight (==text==)" aria-label="Highlight">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 11l-6 6v3h3l6-6"/><path d="M22 12l-4.6 4.6a2 2 0 01-2.8 0l-5.2-5.2a2 2 0 010-2.8L14 4"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={!!activeFormats?.code} aria-pressed={!!activeFormats?.code} onclick={() => fmt("code")} title="Inline Code (Ctrl+`)" aria-label="Inline code">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => fmt("link")} title="Insert Link (Ctrl+K)" aria-label="Insert link">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 007.54.54l3-3a5 5 0 00-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 00-7.54-.54l-3 3a5 5 0 007.07 7.07l1.71-1.71"/></svg>
      </button>

      <div class="sep-mini"></div>

      <button type="button" class="tb-btn" class:active={activeFormats?.listType === "ul"} aria-pressed={activeFormats?.listType === "ul"} onclick={() => fmt("ul")} title="Bullet List" aria-label="Bullet list">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={activeFormats?.listType === "ol"} aria-pressed={activeFormats?.listType === "ol"} onclick={() => fmt("ol")} title="Numbered List" aria-label="Numbered list">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="10" y1="6" x2="21" y2="6"/><line x1="10" y1="12" x2="21" y2="12"/><line x1="10" y1="18" x2="21" y2="18"/><path d="M4 6h1v4"/><path d="M4 10h2"/><path d="M6 18H4c0-1 2-2 2-3s-1-1.5-2-1"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={activeFormats?.listType === "task"} aria-pressed={activeFormats?.listType === "task"} onclick={() => fmt("task")} title="Task Checkbox" aria-label="Task checkbox">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="14" height="14" rx="2"/><polyline points="7 12 10 15 15 9"/></svg>
      </button>
      <button type="button" class="tb-btn" class:active={!!activeFormats?.quote} aria-pressed={!!activeFormats?.quote} onclick={() => fmt("quote")} title="Blockquote" aria-label="Blockquote">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 21c3 0 7-1 7-8V5c0-1.25-.756-2.017-2-2H4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2 1 0 1 0 1 1v1c0 1-1 2-2 2s-1 .008-1 1.031V20c0 1 0 1 1 1z"/><path d="M15 21c3 0 7-1 7-8V5c0-1.25-.757-2.017-2-2h-4c-1.25 0-2 .75-2 1.972V11c0 1.25.75 2 2 2h.75c0 2.25.25 4-2.75 4v3c0 1 0 1 1 1z"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => fmt("codeblock")} title="Code Block" aria-label="Code block">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><polyline points="9 9 6 12 9 15"/><polyline points="15 9 18 12 15 15"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => runAction(onopenTableEditor)} title="Visual Table Editor" aria-label="Visual table">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="2"/><line x1="3" y1="9" x2="21" y2="9"/><line x1="3" y1="15" x2="21" y2="15"/><line x1="9" y1="3" x2="9" y2="21"/><line x1="15" y1="3" x2="15" y2="21"/></svg>
      </button>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "insert"} onclick={(e) => toggleMenu("insert", e)} aria-expanded={openMenu === "insert"}>
          Insert <span class="caret">▾</span>
        </button>
        {#if openMenu === "insert"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("KaTeX Math Block", "math", "$$", () => fmt("math"))}
            {@render menuItem("Mermaid Diagram", "diagram", "", () => fmt("mermaid"))}
            {@render menuItem("GitHub Callout", "callout", "> [!NOTE]", () => fmt("callout"))}
            {@render menuItem("Table of Contents", "toc", "[[TOC]]", () => fmt("toc"))}
            {@render menuItem("Image", "image", "![]()", () => fmt("image"))}
            {@render menuItem("Horizontal Rule", "hr", "---", () => fmt("hr"))}
            <div class="dd-sep"></div>
            {@render menuItem("Superscript (^2^)", "heading", "", () => fmt("sup"))}
            {@render menuItem("Subscript (~2~)", "heading", "", () => fmt("sub"))}
          </div>
        {/if}
      </div>
    </div>

    <div class="spacer"></div>

    <!-- Navigation, View & Menus -->
    <div class="bar-group">
      <button type="button" class="tb-btn" onclick={() => onopenFind?.()} title="Find & Replace (Ctrl+F)" aria-label="Find">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
      </button>
      <button type="button" class="tb-btn" onclick={() => onopenFindInFolder?.()} title="Search in Folder (Ctrl+Shift+F)" aria-label="Search in folder">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/><circle cx="12" cy="13" r="3"/><line x1="16" y1="17" x2="14.2" y2="15.2"/></svg>
      </button>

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
        title="Toggle Right Inspector (Outline, Links, Git, History, Stats)"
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
          <div class="dropdown align-right dd-wide" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("Print / Save as PDF…", "print", "", () => runAction(onprintPdf))}
            {@render menuItem("Export Standalone HTML…", "export", "", () => runAction(onexportHtml))}
            {@render menuItem("Copy Rendered HTML", "copy", "", () => runAction(oncopyHtml))}
            {@render menuItem("Save As…", "save", "Ctrl+Shift+S", () => runAction(onsaveFileAs))}
            <div class="dd-sep"></div>
            {@render menuItem("Word Document (.docx)…", "file", "", () => runAction(onexportDocx))}
            {@render menuItem("EPUB E-Book (.epub)…", "book", "", () => runAction(onexportEpub))}
            {@render menuItem("LaTeX Source (.tex)…", "math", "", () => runAction(onexportLatex))}
            {@render menuItem("Publish Static Site…", "globe", "", () => runAction(onexportStaticSite))}
          </div>
        {/if}
      </div>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "tools"} onclick={(e) => toggleMenu("tools", e)} aria-expanded={openMenu === "tools"}>
          Tools <span class="caret">▾</span>
        </button>
        {#if openMenu === "tools"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown align-right dd-wide" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("Presentation Slides", "slides", "", () => runAction(onstartPresentation))}
            {@render menuItem(hasSplitPane ? "Close Split Pane" : "Open Secondary File Pane", "split", "", () => runAction(ontoggleSplitPane), hasSplitPane)}
            <div class="dd-sep"></div>
            {@render menuItem("Git Source Control…", "git", "", () => runAction(onopenGit))}
            {@render menuItem("Version History & Diff…", "history", "", () => runAction(onopenHistory))}
            {@render menuItem("Undo Timeline…", "clock", "", () => runAction(onopenUndoTimeline))}
            {@render menuItem("Knowledge Graph…", "graph", "", () => runAction(onopenGraph))}
            {@render menuItem("Daily Notes Calendar…", "calendar", "", () => runAction(onopenCalendar))}
            {@render menuItem("Writing Stats & Pomodoro…", "stats", "", () => runAction(onopenStats))}
            <div class="dd-sep"></div>
            {@render menuItem("Focus Mode", "eye", "", () => runAction(ontoggleFocusMode), focusMode)}
            {@render menuItem("Typewriter Mode", "eye", "", () => runAction(ontoggleTypewriter), typewriterMode)}
            {@render menuItem("Zen Mode", "eye", "F11", () => runAction(ontoggleZenMode), zenMode)}
            <div class="dd-sep"></div>
            {@render menuItem("AI Writing Assistant…", "ai", "", () => runAction(onopenAi))}
            {@render menuItem("Encrypt / Decrypt Buffer…", "lock", "", () => runAction(onopenEncrypt))}
            {@render menuItem("Plugins & Hooks…", "plugin", "", () => runAction(onopenPlugins))}
            {@render menuItem("Trash & Restore…", "trash", "", () => runAction(onopenTrash))}
          </div>
        {/if}
      </div>

      <div class="menu-wrap">
        <button type="button" class="tb-menu-btn" class:active={openMenu === "help"} onclick={(e) => toggleMenu("help", e)} aria-expanded={openMenu === "help"}>
          Help <span class="caret">▾</span>
        </button>
        {#if openMenu === "help"}
          <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
          <div class="dropdown align-right dd-wide" tabindex="-1" onclick={(e) => e.stopPropagation()} role="menu">
            {@render menuItem("Keyboard Shortcuts…", "keyboard", "Ctrl+/", () => runAction(onopenShortcuts))}
            {@render menuItem("Sample Showcase.md", "star", "", () => runAction(onopenSampleMarkdown))}
            {@render menuItem("Tildex User Guide", "book", "", () => runAction(onopenUserGuide))}
            {@render menuItem("Interactive Welcome Tour", "callout", "", () => runAction(onopenWelcome))}
            <div class="dd-sep"></div>
            {@render menuItem("About Tildex & Updates", "callout", "", () => runAction(onopenAbout))}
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
    gap: 4px;
    padding: 4px 10px;
    min-height: 36px;
    background: var(--color-toolbar-bg);
    overflow: visible;
  }

  .bar-group {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .sep {
    width: 1px;
    height: 18px;
    background: var(--color-border);
    margin: 0 3px;
    flex-shrink: 0;
  }

  .sep-mini {
    width: 1px;
    height: 14px;
    background: var(--color-border-subtle, var(--color-border));
    margin: 0 2px;
    flex-shrink: 0;
  }

  .spacer {
    flex: 1;
    min-width: 8px;
  }

  .tb-btn, .tb-menu-btn, .tb-pill {
    padding: 4px 6px;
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
    min-width: 26px;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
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
    padding: 2px 7px;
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
    min-width: 210px;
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

  .dropdown.dd-wide {
    min-width: 248px;
  }

  .dropdown.align-right {
    left: auto;
    right: 0;
  }

  .dd-item {
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    padding: 6px 8px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--color-text);
    font-size: 12px;
    cursor: pointer;
    width: 100%;
  }

  .dd-item:hover {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }

  .dd-icon {
    width: 14px;
    height: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    opacity: 0.85;
  }

  .dd-label {
    flex: 1;
    white-space: nowrap;
  }

  .dd-check {
    color: var(--color-accent);
    font-size: 12px;
    font-weight: 700;
  }

  .dd-shortcut {
    margin-left: 12px;
    font-size: 10.5px;
    color: var(--color-muted);
    font-family: var(--font-mono);
    flex-shrink: 0;
  }

  .dd-sub {
    display: flex;
    flex-direction: column;
    gap: 1px;
    margin: 2px 4px 4px 22px;
    padding-left: 6px;
    border-left: 1px solid var(--color-border);
  }

  .dd-sub-item {
    text-align: left;
    padding: 4px 8px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--color-text-secondary);
    font-size: 11.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    cursor: pointer;
  }

  .dd-sub-item:hover {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }

  .dd-empty {
    padding: 4px 8px;
    font-size: 11px;
    color: var(--color-muted);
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
