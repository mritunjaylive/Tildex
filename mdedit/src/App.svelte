<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { open as openDialog, save as saveDialog, ask, message } from "@tauri-apps/plugin-dialog";

  import Toolbar from "./lib/components/Toolbar.svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import EditorPane from "./lib/components/EditorPane.svelte";
  import PreviewPane from "./lib/components/PreviewPane.svelte";
  import FindReplace from "./lib/components/FindReplace.svelte";
  import FindInFolder from "./lib/components/FindInFolder.svelte";
  import SettingsPanel from "./lib/components/SettingsPanel.svelte";
  import CommandPalette from "./lib/components/CommandPalette.svelte";
  import QuickOpen from "./lib/components/QuickOpen.svelte";
  import OutlineSidebar from "./lib/components/OutlineSidebar.svelte";
  import type { Command } from "./lib/components/CommandPalette.svelte";

  import AboutDialog from "./lib/components/AboutDialog.svelte";

  import { tabsStore, activeTabId } from "./lib/stores/tabs";
  import { settings } from "./lib/stores/settings";
  import { workspace } from "./lib/stores/workspace";
  import { saveSession, loadSession } from "./lib/stores/session";
  import type { Tab } from "./lib/stores/tabs";
  import type { DirEntry } from "./lib/stores/workspace";

  import { syncEditorToPreview } from "./lib/preview/scrollsync";
  import type { EditorView } from "@codemirror/view";

  // ── Reactive state ────────────────────────────────────────────────────────

  let tabs: Tab[] = $state([]);
  let activeId = $state("");
  let activeTab = $derived(tabs.find((t) => t.id === activeId));

  let editorRef: EditorPane | undefined = $state();
  let previewRef: HTMLElement | undefined = $state();
  let editorViewRef: EditorView | undefined = $state();

  let cursorLine = $state(1);
  let cursorCol = $state(1);
  let selectionCount = $state(0);
  let editorLineCount = $state(1);
  let saveStatus: "saved" | "unsaved" | "saving" = $state("saved");
  let isFileDragOver = $state(false);

  // Panel visibility
  let showFind = $state(false);
  let showFindInFolder = $state(false);
  let showSettings = $state(false);
  let showPalette = $state(false);
  let showQuickOpen = $state(false);
  let showAbout = $state(false);
  let showOutline = $state(false);

  // All files in workspace for quick-open
  let workspaceFiles: { name: string; path: string; relativePath: string }[] = $state([]);
  let recentFiles: string[] = $state([]);

  let splitContainer: HTMLElement;
  let isDragging = $state(false);
  let recoveryInterval: ReturnType<typeof setInterval> | null = null;
  let sessionSaveTimer: ReturnType<typeof setTimeout> | null = null;

  let systemDark = $state(
    typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: dark)").matches
  );

  // ── Computed ──────────────────────────────────────────────────────────────

  const wordCount = $derived(countWords(activeTab?.content ?? ""));
  const charCount = $derived(activeTab?.content.length ?? 0);
  const lineCount = $derived(activeTab ? editorLineCount : 1);
  const isDark = $derived(
    $settings.theme === "dark" ||
    ($settings.theme === "system" && systemDark)
  );

  function countWords(text: string): number {
    let count = 0;
    let inWord = false;
    for (let i = 0; i < text.length; i++) {
      const code = text.charCodeAt(i);
      const isSpace = code === 32 || code === 10 || code === 13 || code === 9;
      if (isSpace) {
        inWord = false;
      } else if (!inWord) {
        inWord = true;
        count++;
      }
    }
    return count;
  }

  tabsStore.subscribe((t) => { tabs = t; });
  activeTabId.subscribe((id) => { activeId = id; });

  // ── Session autosave ──────────────────────────────────────────────────────

  function queueSessionSave() {
    if (sessionSaveTimer) clearTimeout(sessionSaveTimer);
    sessionSaveTimer = setTimeout(() => {
      saveSession({
        tabs: tabs.map(t => ({ id: t.id, filePath: t.filePath, title: t.title, content: t.content })),
        activeTabId: activeId,
        workspaceFolder: $workspace.folderPath,
      });
    }, 1000);
  }

  // ── Lifecycle ─────────────────────────────────────────────────────────────

  onMount(() => {
    applyAppearance();

    const mediaQuery = window.matchMedia("(prefers-color-scheme: dark)");
    const onMediaChange = (e: MediaQueryListEvent) => { systemDark = e.matches; };
    mediaQuery.addEventListener("change", onMediaChange);

    let unlistenOpen: (() => void) | undefined;
    let unlisten: (() => void) | undefined;
    let unlistenDragDrop: (() => void) | undefined;
    let destroyed = false;

    (async () => {
      // Restore previous session
      const session = loadSession();
      if (session) {
        // Open workspace folder
        if (session.workspaceFolder) {
          await workspace.openFolder(session.workspaceFolder);
          await buildWorkspaceFiles(session.workspaceFolder);
        }
        // Restore tabs that have file paths or unsaved content
        for (const st of session.tabs) {
          if (st.filePath) {
            try {
              const content = await invoke<string>("read_file", { path: st.filePath });
              tabsStore.openFile(st.filePath, content);
            } catch {
              // File may have been deleted; open with saved content
              tabsStore.openFile(st.filePath, st.content);
            }
          }
        }
        if (session.activeTabId) {
          const exists = tabs.find(t => t.filePath === session.tabs.find(s => s.id === session.activeTabId)?.filePath);
          if (exists) activeTabId.set(exists.id);
        }
      }

      await checkRecovery();
      if (destroyed) return;
      recoveryInterval = setInterval(autoSaveRecovery, 2000);

      try {
        recentFiles = await invoke<string[]>("get_recent_files");
      } catch {}

      // Listen for file opened via CLI argument, OS file association, or context menu
      unlistenOpen = await listen<{ path: string }>("open-file-arg", ({ payload }) => {
        handleOpenFile(payload.path);
      });

      try {
        const pendingPath = await invoke<string | null>("take_pending_open_file");
        if (pendingPath) {
          await handleOpenFile(pendingPath);
        }
      } catch {}

      // Listen for external file changes
      unlisten = await listen<{ path: string }>("file-changed", async ({ payload }) => {
        const tab = tabs.find(t => t.filePath === payload.path);
        if (!tab) return;
        const reload = await ask(`"${tab.title}" was changed externally. Reload?`, {
          title: "File Changed",
          kind: "info",
        });
        if (reload) {
          const content = await invoke<string>("read_file", { path: payload.path });
          tabsStore.updateContent(tab.id, content);
          if (tab.id === activeId) editorRef?.setContent(content);
        }
      });

      // Listen for native OS drag-and-drop file events
      unlistenDragDrop = await getCurrentWebview().onDragDropEvent(async (event) => {
        if (event.payload.type === "enter") {
          isFileDragOver = true;
        } else if (event.payload.type === "leave") {
          isFileDragOver = false;
        } else if (event.payload.type === "drop") {
          isFileDragOver = false;
          for (const p of event.payload.paths) {
            if (/\.(md|markdown|mdown|txt)$/i.test(p)) {
              await handleOpenFile(p);
            }
          }
        }
      });
    })();

    return () => {
      destroyed = true;
      mediaQuery.removeEventListener("change", onMediaChange);
      if (recoveryInterval) clearInterval(recoveryInterval);
      if (sessionSaveTimer) clearTimeout(sessionSaveTimer);
      unlistenOpen?.();
      unlisten?.();
      unlistenDragDrop?.();
    };
  });

  // ── Recovery ──────────────────────────────────────────────────────────────

  async function checkRecovery() {
    const tab = tabsStore.getActive();
    if (!tab || !tab.filePath) return;
    try {
      const recovered = await invoke<string | null>("read_recovery", { filePath: tab.filePath });
      if (recovered && recovered !== tab.savedContent) {
        const yes = await ask("A recovery file was found. Restore it?", {
          title: "Recovery",
          kind: "info",
          okLabel: "Restore",
          cancelLabel: "Discard",
        });
        if (yes) {
          tabsStore.updateContent(tab.id, recovered);
          editorRef?.setContent(recovered);
        } else {
          await invoke("delete_recovery", { filePath: tab.filePath });
        }
      }
    } catch {}
  }

  async function autoSaveRecovery() {
    const tab = tabsStore.getActive();
    if (!tab || !tab.isDirty) return;
    const fp = tab.filePath ?? `__untitled_${tab.id}__`;
    try {
      await invoke("save_recovery", { filePath: fp, content: tab.content });
    } catch {}
  }

  // ── File operations ───────────────────────────────────────────────────────

  async function handleOpenFile(path?: string) {
    let filePath = path;
    if (!filePath) {
      const selected = await openDialog({
        multiple: false,
        filters: [{ name: "Markdown", extensions: ["md", "markdown", "mdown"] }, { name: "All Files", extensions: ["*"] }],
      });
      if (!selected || Array.isArray(selected)) return;
      filePath = selected;
    }
    const content = await invoke<string>("read_file", { path: filePath });
    tabsStore.openFile(filePath, content);
    await invoke("add_recent_file", { filePath });
    recentFiles = await invoke<string[]>("get_recent_files").catch(() => recentFiles);
    editorRef?.setContent(content);
    // Start watching for external changes
    invoke("watch_file", { path: filePath }).catch(() => {});
    queueSessionSave();
  }

  async function closeTabWithConfirm(tabId: string) {
    const tab = tabs.find(t => t.id === tabId);
    if (tab?.isDirty) {
      const yes = await ask(`"${tab.title}" has unsaved changes. Close anyway?`, {
        title: "Unsaved Changes",
        kind: "warning",
      });
      if (!yes) return;
    }
    tabsStore.closeTab(tabId);
    queueSessionSave();
  }

  async function handleSaveFile() {
    const tab = tabsStore.getActive();
    if (!tab) return;
    if (!tab.filePath) { await handleSaveFileAs(); return; }
    saveStatus = "saving";
    try {
      await invoke("write_file", { path: tab.filePath, content: tab.content });
      tabsStore.markSaved(tab.id, tab.filePath);
      await invoke("delete_recovery", { filePath: tab.filePath });
      saveStatus = "saved";
    } catch (e) {
      await message(`Save failed: ${e}`, { title: "Error", kind: "error" });
      saveStatus = "unsaved";
    }
    queueSessionSave();
  }

  async function handleSaveFileAs() {
    const tab = tabsStore.getActive();
    if (!tab) return;
    const savePath = await saveDialog({ filters: [{ name: "Markdown", extensions: ["md"] }] });
    if (!savePath) return;
    saveStatus = "saving";
    try {
      await invoke("write_file", { path: savePath, content: tab.content });
      tabsStore.markSaved(tab.id, savePath);
      await invoke("add_recent_file", { filePath: savePath });
      recentFiles = await invoke<string[]>("get_recent_files").catch(() => recentFiles);
      await invoke("delete_recovery", { filePath: savePath });
      saveStatus = "saved";
    } catch (e) {
      await message(`Save failed: ${e}`, { title: "Error", kind: "error" });
      saveStatus = "unsaved";
    }
    queueSessionSave();
  }

  async function handleOpenFolder() {
    const selected = await openDialog({ directory: true, multiple: false });
    if (!selected || Array.isArray(selected)) return;
    const p = selected as string;
    await workspace.openFolder(p);
    await buildWorkspaceFiles(p);
    queueSessionSave();
  }

  async function buildWorkspaceFiles(folderPath: string) {
    // Flatten the folder tree one level deep for quick-open
    try {
      const entries = await invoke<DirEntry[]>("list_directory", { path: folderPath });
      workspaceFiles = entries
        .filter(e => !e.is_dir && e.is_markdown)
        .map(e => ({
          name: e.name,
          path: e.path,
          relativePath: e.path.startsWith(folderPath)
            ? e.path.slice(folderPath.length).replace(/^[\\/]/, "")
            : e.path,
        }));
    } catch {}
  }

  async function handleExportHtml() {
    const tab = tabsStore.getActive();
    if (!tab) return;
    const savePath = await saveDialog({ filters: [{ name: "HTML", extensions: ["html"] }] });
    if (!savePath) return;
    try {
      await invoke("export_html", {
        req: { doc_id: tab.id, source: tab.content, output_path: savePath, title: tab.title, style: $settings.previewStyle },
      });
      await message("Exported successfully!", { title: "Export", kind: "info" });
    } catch (e) {
      await message(`Export failed: ${e}`, { title: "Error", kind: "error" });
    }
  }

  function handlePrintPdf() {
    // Switch to preview-only temporarily, trigger browser print, then restore
    const prev = $settings.viewMode;
    settings.update(s => ({ ...s, viewMode: "preview" }));
    setTimeout(() => {
      window.print();
      settings.update(s => ({ ...s, viewMode: prev }));
    }, 150);
  }

  // ── Find / Replace ────────────────────────────────────────────────────────

  function handleFind(detail: { query: string; caseSensitive: boolean; useRegex: boolean; direction: "next" | "prev" }) {
    // Delegate to CodeMirror's built-in search panel via keyboard simulation
    // The CodeMirror search extension is already registered; we just trigger it.
    editorRef?.triggerFind(detail);
  }

  function handleReplace(detail: { query: string; replacement: string; caseSensitive: boolean; useRegex: boolean }) {
    editorRef?.triggerReplace(detail);
  }

  function handleReplaceAll(detail: { query: string; replacement: string; caseSensitive: boolean; useRegex: boolean }) {
    editorRef?.triggerReplaceAll(detail);
  }

  // ── Keyboard shortcuts ────────────────────────────────────────────────────

  function handleKeydown(e: KeyboardEvent) {
    const ctrl = e.ctrlKey || e.metaKey;
    if (ctrl && !e.shiftKey && e.key === "o") { e.preventDefault(); handleOpenFile(); }
    if (ctrl && !e.shiftKey && e.key === "s") { e.preventDefault(); handleSaveFile(); }
    if (ctrl && e.shiftKey && e.key === "S") { e.preventDefault(); handleSaveFileAs(); }
    if (ctrl && !e.shiftKey && e.key === "t") { e.preventDefault(); tabsStore.newTab(); queueSessionSave(); }
    if (ctrl && !e.shiftKey && e.key === "w") { e.preventDefault(); if (activeId) closeTabWithConfirm(activeId); }
    if (ctrl && !e.shiftKey && e.key === "e") { e.preventDefault(); cycleViewMode(); }
    if (ctrl && e.key === "\\") { e.preventDefault(); settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible })); }
    if (e.key === "F11") { e.preventDefault(); settings.update(s => ({ ...s, zenMode: !s.zenMode })); }
    if (ctrl && !e.shiftKey && e.key === "f") { e.preventDefault(); showFind = !showFind; showFindInFolder = false; }
    if (ctrl && e.shiftKey && e.key === "F") { e.preventDefault(); showFindInFolder = !showFindInFolder; showFind = false; }
    if (ctrl && !e.shiftKey && e.key === "p") { e.preventDefault(); showQuickOpen = true; }
    if (ctrl && e.shiftKey && e.key === "P") { e.preventDefault(); showPalette = true; }
    if (ctrl && e.shiftKey && e.key === ",") { e.preventDefault(); showSettings = true; }
  }

  function cycleViewMode() {
    settings.update(s => {
      const modes = ["editor", "split", "preview"] as const;
      const idx = modes.indexOf(s.viewMode);
      return { ...s, viewMode: modes[(idx + 1) % modes.length] };
    });
  }

  // ── Content change ────────────────────────────────────────────────────────

  function handleContentChange(text: string) {
    if (!activeId) return;
    tabsStore.updateContent(activeId, text);
    saveStatus = "unsaved";
    queueSessionSave();
  }

  // ── Scroll sync ───────────────────────────────────────────────────────────

  function handleScroll(view: EditorView) {
    if (!previewRef || $settings.viewMode !== "split") return;
    syncEditorToPreview(view, previewRef);
  }

  // ── Jump to line (from outline or find-in-folder) ─────────────────────────

  function jumpToLine(line: number) {
    editorRef?.jumpToLine(line);
  }

  // ── Theme & UI Appearance ─────────────────────────────────────────────────

  function applyAppearance() {
    const dark = $settings.theme === "dark" || ($settings.theme === "system" && systemDark);
    const accent = $settings.accentColor || "#3b82f6";
    const root = document.documentElement;
    root.classList.toggle("dark", dark);
    root.dataset.density = $settings.uiDensity;
    root.style.setProperty("--ui-font-size", `${$settings.uiFontSize}px`);
    root.style.setProperty("--color-accent", accent);
    root.style.setProperty("--color-accent-hover", accent);
    root.style.setProperty("--color-accent-subtle", `color-mix(in srgb, ${accent} 16%, transparent)`);
    root.style.setProperty("--color-cursor", accent);
  }

  $effect(() => { applyAppearance(); });

  // ── Divider drag ──────────────────────────────────────────────────────────

  function startDrag(e: MouseEvent) { isDragging = true; e.preventDefault(); }

  function onMouseMove(e: MouseEvent) {
    if (!isDragging || !splitContainer) return;
    const rect = splitContainer.getBoundingClientRect();
    const pct = Math.max(20, Math.min(80, ((e.clientX - rect.left) / rect.width) * 100));
    settings.update(s => ({ ...s, editorWidth: pct }));
  }

  function stopDrag() { isDragging = false; }

  // ── Command palette commands ──────────────────────────────────────────────

  const paletteCommands: Command[] = [
    { id: "new-tab",        label: "New Tab",                shortcut: "Ctrl+T",         action: () => tabsStore.newTab() },
    { id: "open-file",      label: "Open File…",             shortcut: "Ctrl+O",         action: () => handleOpenFile() },
    { id: "open-folder",    label: "Open Folder…",           shortcut: "",               action: () => handleOpenFolder() },
    { id: "save",           label: "Save",                   shortcut: "Ctrl+S",         action: () => handleSaveFile() },
    { id: "save-as",        label: "Save As…",               shortcut: "Ctrl+Shift+S",   action: () => handleSaveFileAs() },
    { id: "export-html",    label: "Export as HTML",         shortcut: "",               action: () => handleExportHtml() },
    { id: "export-pdf",     label: "Print / Export as PDF",  shortcut: "Ctrl+P (Print)", action: () => handlePrintPdf() },
    { id: "find",           label: "Find / Replace",         shortcut: "Ctrl+F",         action: () => { showFind = true; } },
    { id: "find-folder",    label: "Find in Folder",         shortcut: "Ctrl+Shift+F",   action: () => { showFindInFolder = true; } },
    { id: "quick-open",     label: "Quick Open File",        shortcut: "Ctrl+P",         action: () => { showQuickOpen = true; } },
    { id: "toggle-split",   label: "Cycle View Mode",        shortcut: "Ctrl+E",         action: () => cycleViewMode() },
    { id: "toggle-sidebar", label: "Toggle Sidebar",         shortcut: "Ctrl+\\",        action: () => settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible })) },
    { id: "toggle-outline", label: "Toggle Outline",         shortcut: "",               action: () => { showOutline = !showOutline; } },
    { id: "zen-mode",       label: "Toggle Zen Mode",        shortcut: "F11",            action: () => settings.update(s => ({ ...s, zenMode: !s.zenMode })) },
    { id: "settings",       label: "Open Settings",          shortcut: "Ctrl+Shift+,",   action: () => { showSettings = true; } },
    { id: "theme-light",    label: "Theme: Light",           action: () => settings.update(s => ({ ...s, theme: "light" })) },
    { id: "theme-dark",     label: "Theme: Dark",            action: () => settings.update(s => ({ ...s, theme: "dark" })) },
    { id: "theme-system",   label: "Theme: System",          action: () => settings.update(s => ({ ...s, theme: "system" })) },
    { id: "preview-github", label: "Preview Style: GitHub",  action: () => settings.update(s => ({ ...s, previewStyle: "github" })) },
    { id: "preview-serif",  label: "Preview Style: Serif",   action: () => settings.update(s => ({ ...s, previewStyle: "serif" })) },
    { id: "scheme-vivid",   label: "Syntax: Vivid High-Contrast", action: () => settings.update(s => ({ ...s, editorColorScheme: "vivid" })) },
    { id: "scheme-monokai", label: "Syntax: Monokai Pro",         action: () => settings.update(s => ({ ...s, editorColorScheme: "monokai" })) },
    { id: "scheme-solar",   label: "Syntax: Solar Amber",         action: () => settings.update(s => ({ ...s, editorColorScheme: "solar" })) },
    { id: "density-toggle", label: "Toggle Compact UI Density",   action: () => settings.update(s => ({ ...s, uiDensity: s.uiDensity === "compact" ? "comfortable" : "compact" })) },
    { id: "register-ctx",   label: "Add 'Open with Tildex' to Explorer Context Menu", action: async () => {
      try {
        await invoke("register_context_menu");
        await message("'Open with Tildex' context menu added for .md, .markdown, and .mdown files.", { title: "Tildex", kind: "info" });
      } catch (e) {
        await message(`Failed to register context menu: ${e}`, { title: "Error", kind: "error" });
      }
    } },
    { id: "unregister-ctx", label: "Remove 'Open with Tildex' from Explorer Context Menu", action: async () => {
      try {
        await invoke("unregister_context_menu");
        await message("'Open with Tildex' context menu removed.", { title: "Tildex", kind: "info" });
      } catch (e) {
        await message(`Failed to remove context menu: ${e}`, { title: "Error", kind: "error" });
      }
    } },
    { id: "about",         label: "About Tildex",           action: () => { showAbout = true; } },
    { id: "close-tab",      label: "Close Tab",              shortcut: "Ctrl+W",         action: () => { if (activeId) closeTabWithConfirm(activeId); } },
  ];

  const allPaletteCommands = $derived([
    ...paletteCommands,
    ...recentFiles.map((fp, i) => ({
      id: `recent-${i}`,
      label: `Recent: ${fp.split(/[\\/]/).pop()}`,
      action: () => handleOpenFile(fp),
    })),
  ]);
</script>

<svelte:window
  on:keydown={handleKeydown}
  on:mousemove={onMouseMove}
  on:mouseup={stopDrag}
/>

<div class="app" class:zen={$settings.zenMode}>
  {#if !$settings.zenMode}
    <Toolbar
      viewMode={$settings.viewMode}
      isDirty={activeTab?.isDirty ?? false}
      fileName={activeTab?.title ?? ""}
      onformat={(d) => editorRef?.dispatchFormat(d.type)}
      onnewFile={() => tabsStore.newTab()}
      onopenFile={() => handleOpenFile()}
      onsaveFile={handleSaveFile}
      onsaveFileAs={handleSaveFileAs}
      onexportHtml={handleExportHtml}
      onprintPdf={handlePrintPdf}
      ontoggleSidebar={() => settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible }))}
      onsetViewMode={(d) => settings.update(s => ({ ...s, viewMode: d.mode }))}
      ontoggleOutline={() => { showOutline = !showOutline; }}
      onopenSettings={() => { showSettings = true; }}
      onopenPalette={() => { showPalette = true; }}
    />

    <TabBar
      {tabs}
      activeTabId={activeId}
      onselectTab={(d) => { activeTabId.set(d.id); editorRef?.setContent(tabs.find(t => t.id === d.id)?.content ?? ""); }}
      oncloseTab={(d) => closeTabWithConfirm(d.id)}
      onnewTab={() => { tabsStore.newTab(); queueSessionSave(); }}
      onreorderTab={(d) => { tabsStore.reorderTab(d.fromIndex, d.toIndex); queueSessionSave(); }}
    />
  {/if}

  <div class="main-area">
    <!-- Left sidebar: file tree OR find-in-folder -->
    {#if $settings.sidebarVisible && !$settings.zenMode}
      {#if showFindInFolder}
        <FindInFolder
          visible={true}
          folderPath={$workspace.folderPath}
          onopen={async (d) => {
            await handleOpenFile(d.path);
            jumpToLine(d.line);
            showFindInFolder = false;
          }}
          onclose={() => { showFindInFolder = false; }}
        />
      {:else}
        <Sidebar
          folderPath={$workspace.folderPath}
          entries={$workspace.entries}
          loading={$workspace.loading}
          activeFilePath={activeTab?.filePath ?? null}
          {recentFiles}
          onopenFile={(d) => handleOpenFile(d.path)}
          onopenFolder={handleOpenFolder}
        />
      {/if}
    {/if}

    <!-- Split container -->
    <div
      class="split-container"
      bind:this={splitContainer}
      class:view-editor={$settings.viewMode === "editor"}
      class:view-preview={$settings.viewMode === "preview"}
      class:view-split={$settings.viewMode === "split"}
    >
      {#if $settings.viewMode !== "preview"}
        <div class="editor-area" style="flex: {$settings.editorWidth}" role="region" aria-label="Editor">
          <div style="position:relative; flex:1; overflow:hidden; display:flex; flex-direction:column;">
            <FindReplace
              visible={showFind}
              onclose={() => { showFind = false; }}
              onfind={handleFind}
              onreplace={handleReplace}
              onreplaceAll={handleReplaceAll}
            />
            <EditorPane
              bind:this={editorRef}
              content={activeTab?.content ?? ""}
              settings={$settings}
              {isDark}
              onChange={handleContentChange}
              onCursorChange={(l, c, sel, lines) => { cursorLine = l; cursorCol = c; selectionCount = sel; editorLineCount = lines; }}
              onScroll={handleScroll}
            />
          </div>
        </div>
      {/if}

      {#if $settings.viewMode === "split"}
        <button
          class="divider"
          aria-label="Resize panels. Use left/right arrow keys to adjust."
          onmousedown={startDrag}
          onkeydown={(e) => {
            if (e.key === "ArrowLeft") settings.update(s => ({ ...s, editorWidth: Math.max(20, s.editorWidth - 2) }));
            if (e.key === "ArrowRight") settings.update(s => ({ ...s, editorWidth: Math.min(80, s.editorWidth + 2) }));
          }}
        ></button>
      {/if}

      {#if $settings.viewMode !== "editor"}
        <div class="preview-area" style="flex: {100 - $settings.editorWidth}" role="region" aria-label="Preview">
          {#if activeTab}
            <PreviewPane
              bind:containerEl={previewRef}
              docId={activeTab.id}
              content={activeTab.content}
              previewStyle={$settings.previewStyle}
              previewWidth={$settings.previewWidth}
              customCss={$settings.customCss}
              {isDark}
              onjumpToLine={(d) => jumpToLine(d.line)}
            />
          {/if}
        </div>
      {/if}

      <!-- Outline sidebar -->
      {#if showOutline && !$settings.zenMode}
        <OutlineSidebar
          content={activeTab?.content ?? ""}
          {cursorLine}
          onjump={(d) => jumpToLine(d.line)}
        />
      {/if}
    </div>
  </div>

  {#if !$settings.zenMode}
    <StatusBar
      line={cursorLine}
      col={cursorCol}
      {wordCount}
      {charCount}
      {lineCount}
      {selectionCount}
      {saveStatus}
      filePath={activeTab?.filePath ?? null}
    />
  {/if}
  {#if isFileDragOver}
    <div class="drop-overlay" aria-hidden="true">
      <div class="drop-box">Drop Markdown file to open</div>
    </div>
  {/if}
</div>

<!-- Overlays -->
<SettingsPanel visible={showSettings} onclose={() => { showSettings = false; }} />
<AboutDialog visible={showAbout} onclose={() => { showAbout = false; }} />

<CommandPalette
  visible={showPalette}
  commands={allPaletteCommands}
  onclose={() => { showPalette = false; }}
/>

<QuickOpen
  visible={showQuickOpen}
  files={workspaceFiles}
  onselect={(d) => { handleOpenFile(d.path); showQuickOpen = false; }}
  onclose={() => { showQuickOpen = false; }}
/>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
    background: var(--color-bg);
    color: var(--color-text);
  }

  .main-area { display: flex; flex: 1; overflow: hidden; }

  .split-container { display: flex; flex: 1; overflow: hidden; }

  .editor-area, .preview-area {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
    position: relative;
  }

  .divider {
    width: 4px;
    background: var(--color-border-subtle);
    cursor: col-resize;
    flex-shrink: 0;
    border: none;
    border-left: 1px solid var(--color-border);
    padding: 0;
    outline: none;
    transition: background 0.15s, border-color 0.15s;
  }

  .divider:hover, .divider:focus {
    background: var(--color-accent);
    border-left-color: var(--color-accent);
  }

  .drop-overlay {
    position: fixed;
    inset: 0;
    background: var(--color-accent-subtle);
    border: 2px dashed var(--color-accent);
    z-index: 500;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    backdrop-filter: blur(2px);
  }

  .drop-box {
    padding: 16px 28px;
    border-radius: 10px;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    font-size: 15px;
    font-weight: 600;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.28);
  }
</style>
