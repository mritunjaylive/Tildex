<script lang="ts">
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { emit, listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { open as openDialog, save as saveDialog, ask } from "@tauri-apps/plugin-dialog";

  import Toolbar from "./lib/components/Toolbar.svelte";
  import TabBar from "./lib/components/TabBar.svelte";
  import StatusBar from "./lib/components/StatusBar.svelte";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import EditorPane from "./lib/components/EditorPane.svelte";
  import PreviewPane from "./lib/components/PreviewPane.svelte";
  import FindReplace, { type FindOptions } from "./lib/components/FindReplace.svelte";
  import type { Command } from "./lib/components/CommandPalette.svelte";
  import type { PrintOptions } from "./lib/components/PrintDialog.svelte";
  import type { TableData } from "./lib/components/TableEditorModal.svelte";
  import type { UndoCheckpoint } from "./lib/components/UndoTimelineModal.svelte";
  import type { InspectorTab } from "./lib/components/RightInspector.svelte";
  import type { ActiveFormats } from "./lib/editor/format";
  import ToastContainer from "./lib/components/ToastContainer.svelte";

  const lazyCache = new Map<string, Promise<any>>();
  function lazyComp<T = any>(key: string, loader: () => Promise<{ default: T }>): Promise<T> {
    let p = lazyCache.get(key);
    if (!p) {
      p = loader().then((m) => m.default);
      lazyCache.set(key, p);
    }
    return p;
  }

  import { tabsStore, activeTabId } from "./lib/stores/tabs";
  import { settings, type PluginItem } from "./lib/stores/settings";
  import { workspace } from "./lib/stores/workspace";
  import { workspaceIndex } from "./lib/stores/workspaceIndex";
  import { saveSession, loadSession } from "./lib/stores/session";
  import { toast } from "./lib/stores/toast";
  import { getWelcomeMarkdown, getSampleShowcaseMarkdown, getUserGuideMarkdown, type DocTemplate } from "./lib/templates";
  import { isEncryptedDocument } from "./lib/crypto";
  import { runPluginCode, runOnSavePlugins, type PluginApiContext } from "./lib/plugins";
  import type { Tab } from "./lib/stores/tabs";

  import { syncEditorToPreview, syncPreviewToEditor } from "./lib/preview/scrollsync";
  import { rethemeMermaid } from "./lib/preview/mermaid";
  import type { EditorView } from "@codemirror/view";

  // ── Reactive state ────────────────────────────────────────────────────────

  let tabs: Tab[] = $state([]);
  let activeId = $state("");
  let activeTab = $derived(tabs.find((t) => t.id === activeId));

  let editorRef: EditorPane | undefined = $state();
  let secondaryEditorRef: EditorPane | undefined = $state();
  let sidebarRef: Sidebar | undefined = $state();
  let previewRef: HTMLElement | undefined = $state();
  let editorViewRef: EditorView | undefined = $state();

  let cursorLine = $state(1);
  let cursorCol = $state(1);
  let selectionCount = $state(0);
  let selectionWords = $state(0);
  let editorLineCount = $state(1);
  let scrollProgress = $state(0);
  let saveStatus: "saved" | "unsaved" | "saving" = $state("saved");
  let isFileDragOver = $state(false);
  let findMatchInfo: { current: number; total: number } = $state({ current: 0, total: 0 });

  // Floating Mini-Preview Window mode
  const isMiniWindow = typeof window !== "undefined" && window.location.search.includes("mini=1");
  let miniPreviewOpen = $state(false);
  let miniDoc = $state({ docId: "mini", content: "", filePath: null as string | null, previewStyle: "github" as any, isDark: false });

  // Panel visibility
  let showFind = $state(false);
  let showFindInFolder = $state(false);
  let showSettings = $state(false);
  let showPalette = $state(false);
  let showQuickOpen = $state(false);
  let showAbout = $state(false);
  let inspectorTab = $state<InspectorTab | null>(null);
  function toggleInspectorTab(tab: InspectorTab) {
    inspectorTab = inspectorTab === tab ? null : tab;
  }
  let showHistory = $state(false);
  let showGit = $state(false);
  let showPresentation = $state(false);
  let showTemplates = $state(false);
  let showPrintDialog = $state(false);
  let showTableEditor = $state(false);
  let tableEditorData = $state<TableData | null>(null);
  let showUndoTimeline = $state(false);
  let showTrash = $state(false);
  let showGraph = $state(false);
  let showCalendar = $state(false);
  let showWritingStats = $state(false);
  let showEncrypt = $state(false);
  let encryptMode = $state<"encrypt" | "decrypt">("encrypt");
  let showAi = $state(false);
  let aiSourceText = $state("");
  let aiHasSelection = $state(false);
  let showPlugins = $state(false);
  let showShortcuts = $state(false);
  let activeFormats = $state<ActiveFormats | null>(null);

  // Undo Timeline checkpoints per tab & Pomodoro Timer & Voice Dictation
  let undoCheckpointsMap = $state(new Map<string, UndoCheckpoint[]>());
  let checkpointTimer: ReturnType<typeof setTimeout> | null = null;
  let autoSaveTimer: ReturnType<typeof setTimeout> | null = null;
  let pomoRunning = $state(false);
  let pomoMode = $state<"work" | "break">("work");
  let pomoSecondsLeft = $state(25 * 60);
  let pomoInterval: ReturnType<typeof setInterval> | null = null;
  let dictating = $state(false);
  let speechRec: { stop?: () => void } | null = null;

  // Side-by-side secondary file pane
  let secondaryTabId: string | null = $state(null);
  let secondaryMode: "editor" | "preview" = $state("editor");
  const secondaryTab = $derived(secondaryTabId ? tabs.find((t) => t.id === secondaryTabId) : undefined);

  // All files in workspace for quick-open
  let workspaceFiles: { name: string; path: string; relativePath: string }[] = $state([]);
  let recentFiles: string[] = $state([]);

  let mainAreaEl: HTMLElement | undefined = $state();
  let splitContainer: HTMLElement | undefined = $state();
  let isDragging = $state(false);
  let isDraggingSidebar = $state(false);
  let recoveryInterval: ReturnType<typeof setInterval> | null = null;
  let sessionSaveTimer: ReturnType<typeof setTimeout> | null = null;

  let systemDark = $state(
    typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: dark)").matches
  );

  // ── Computed ──────────────────────────────────────────────────────────────

  let wordCount = $state(0);
  let charCount = $state(0);
  let statsTimer: ReturnType<typeof setTimeout> | null = null;
  let lastStatsTabId = "";
  const lineCount = $derived(activeTab ? editorLineCount : 1);

  $effect(() => {
    const tab = activeTab;
    const text = tab?.content ?? "";
    const sameTab = tab?.id === lastStatsTabId;
    lastStatsTabId = tab?.id ?? "";
    if (statsTimer) clearTimeout(statsTimer);
    if (!sameTab) {
      wordCount = countWords(text);
      charCount = text.length;
      return;
    }
    statsTimer = setTimeout(() => {
      statsTimer = null;
      wordCount = countWords(text);
      charCount = text.length;
    }, 220);
  });
  const isPlainText = $derived(
    Boolean(
      (activeTab?.filePath && /\.txt$/i.test(activeTab.filePath)) ||
      (activeTab?.title && /\.txt$/i.test(activeTab.title))
    )
  );
  const isDark = $derived(
    $settings.theme === "dark" ||
    $settings.theme === "high-contrast" ||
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
        tabs: tabs.map(t => ({ id: t.id, filePath: t.filePath, title: t.title })),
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
    let unlistenFolder: (() => void) | undefined;
    let unlistenMini: (() => void) | undefined;
    let unlistenMiniOpen: (() => void) | undefined;
    let unlistenMiniClose: (() => void) | undefined;
    let unlisten: (() => void) | undefined;
    let unlistenDragDrop: (() => void) | undefined;
    let destroyed = false;

    if (isMiniWindow) {
      (async () => {
        unlistenMini = await listen<typeof miniDoc>("mini-preview-sync", ({ payload }) => {
          miniDoc = payload;
        });
      })();
      return () => {
        mediaQuery.removeEventListener("change", onMediaChange);
        unlistenMini?.();
      };
    }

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
              await invoke("approve_path", { path: st.filePath, isDir: false });
              const content = await invoke<string>("read_file", { path: st.filePath });
              tabsStore.openFile(st.filePath, content);
            } catch {
              // File may have been deleted; open empty tab
              tabsStore.openFile(st.filePath, "");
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

      unlistenMiniOpen = await listen("mini-preview-opened", () => {
        miniPreviewOpen = true;
        if (activeTab) {
          emit("mini-preview-sync", {
            docId: activeTab.id,
            content: activeTab.content,
            filePath: activeTab.filePath,
            previewStyle: $settings.previewStyle,
            isDark,
          }).catch(() => {});
        }
      });
      unlistenMiniClose = await listen("mini-preview-closed", () => {
        miniPreviewOpen = false;
      });
      // Listen for files/folders opened via CLI (`tildex .`, `tildex file.md`), OS association, or single-instance
      unlistenOpen = await listen<{ path: string }>("open-file-arg", ({ payload }) => {
        handleOpenFile(payload.path);
      });
      unlistenFolder = await listen<{ path: string }>("open-folder-arg", async ({ payload }) => {
        await workspace.openFolder(payload.path);
        await buildWorkspaceFiles(payload.path);
        queueSessionSave();
      });

      let openedFromCli = false;
      try {
        const pendingFolder = await invoke<string | null>("take_pending_open_folder");
        if (pendingFolder) {
          await workspace.openFolder(pendingFolder);
          await buildWorkspaceFiles(pendingFolder);
          openedFromCli = true;
        }
        const pendingPath = await invoke<string | null>("take_pending_open_file");
        if (pendingPath) {
          await handleOpenFile(pendingPath);
          openedFromCli = true;
        }
        const pendingStdin = await invoke<string | null>("take_pending_stdin");
        if (pendingStdin) {
          tabsStore.openTemplate("stdin.md", pendingStdin, true);
          editorRef?.setContent(pendingStdin);
          openedFromCli = true;
        }
      } catch {}

      // First-launch Welcome guide when opening fresh with no CLI file/folder
      if (!session && !openedFromCli) {
        try {
          if (!localStorage.getItem("tildex_welcomed")) {
            localStorage.setItem("tildex_welcomed", "1");
            const welcome = getWelcomeMarkdown();
            tabsStore.openTemplate("Welcome to Tildex.md", welcome, true);
            editorRef?.setContent(welcome);
          }
        } catch {}
      }

      // Listen for external file changes
      unlisten = await listen<{ path: string }>("file-changed", ({ payload }) => {
        const tab = tabs.find(t => t.filePath === payload.path);
        if (!tab) return;
        toast.info(`"${tab.title}" changed on disk`, {
          duration: 8000,
          actionLabel: "Reload",
          onAction: async () => {
            try {
              const content = await invoke<string>("read_file", { path: payload.path });
              tabsStore.updateContent(tab.id, content);
              tabsStore.markSaved(tab.id, payload.path);
              if (tab.id === activeId) editorRef?.setContent(content);
              toast.success(`Reloaded "${tab.title}"`);
            } catch (e) {
              toast.error(`Reload failed: ${e}`);
            }
          },
        });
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
            } else if (/\.(png|jpe?g|gif|webp|svg)$/i.test(p)) {
              await handleImportDroppedImage(p);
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
      if (checkpointTimer) clearTimeout(checkpointTimer);
      if (autoSaveTimer) clearTimeout(autoSaveTimer);
      if (statsTimer) clearTimeout(statsTimer);
      if (pomoInterval) clearInterval(pomoInterval);
      speechRec?.stop?.();
      unlistenOpen?.();
      unlistenFolder?.();
      unlistenMini?.();
      unlistenMiniOpen?.();
      unlistenMiniClose?.();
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
        filters: [
          { name: "Markdown & Text", extensions: ["md", "markdown", "mdown", "txt"] },
          { name: "Markdown", extensions: ["md", "markdown", "mdown"] },
          { name: "Plain Text", extensions: ["txt"] },
          { name: "All Files", extensions: ["*"] },
        ],
      });
      if (!selected || Array.isArray(selected)) return;
      filePath = selected;
    }
    await invoke("approve_path", { path: filePath, isDir: false });
    const content = await invoke<string>("read_file", { path: filePath });
    tabsStore.openFile(filePath, content);
    await invoke("add_recent_file", { filePath });
    recentFiles = await invoke<string[]>("get_recent_files").catch(() => recentFiles);
    editorRef?.setContent(content);
    // Start watching for external changes
    invoke("watch_file", { path: filePath }).catch(() => {});
    if (isEncryptedDocument(content)) {
      encryptMode = "decrypt";
      showEncrypt = true;
    }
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
    invoke("clear_doc_cache", { docId: tabId }).catch(() => {});
    queueSessionSave();
  }

  async function closeOtherTabsWithConfirm(keepTabId: string) {
    const others = tabs.filter((t) => t.id !== keepTabId);
    for (const t of others) {
      if (t.isDirty) {
        const yes = await ask(`"${t.title}" has unsaved changes. Close anyway?`, {
          title: "Unsaved Changes",
          kind: "warning",
        });
        if (!yes) return;
      }
    }
    for (const t of others) {
      tabsStore.closeTab(t.id);
      invoke("clear_doc_cache", { docId: t.id }).catch(() => {});
    }
    queueSessionSave();
  }

  function closeSavedTabs() {
    const saved = tabs.filter((t) => !t.isDirty);
    for (const t of saved) {
      tabsStore.closeTab(t.id);
      invoke("clear_doc_cache", { docId: t.id }).catch(() => {});
    }
    queueSessionSave();
  }

  function copyFilePath(path: string) {
    navigator.clipboard?.writeText(path).then(() => {
      toast.success("Copied file path");
    }).catch(() => {});
  }

  function revealFileInExplorer(path: string) {
    invoke("reveal_in_explorer", { path }).catch((e) => toast.error(`Reveal failed: ${e}`));
  }

  async function saveTabById(tabId: string) {
    const tab = tabs.find((t) => t.id === tabId);
    if (!tab) return;
    if (!tab.filePath) {
      if (tab.id === activeId) await handleSaveFileAs();
      return;
    }
    if (tab.id === activeId) saveStatus = "saving";
    try {
      await invoke("write_file", { path: tab.filePath, content: tab.content });
      tabsStore.markSaved(tab.id, tab.filePath);
      await invoke("delete_recovery", { filePath: tab.filePath });
      invoke("save_snapshot", { filePath: tab.filePath, content: tab.content }).catch(() => {});
      await mirrorToSyncFolder(tab.filePath, tab.content);
      await runOnSavePlugins($settings.plugins, makePluginContext());
      if ($workspace.folderPath) workspaceIndex.refresh($workspace.folderPath);
      if (tab.id === activeId) saveStatus = "saved";
    } catch (e) {
      toast.error(`Save failed: ${e}`);
      if (tab.id === activeId) saveStatus = "unsaved";
    }
    queueSessionSave();
  }

  async function handleSaveFile() {
    if (!activeId) return;
    await saveTabById(activeId);
  }

  async function handleExitApp() {
    const dirtyTabs = tabs.filter((t) => t.isDirty);
    if (dirtyTabs.length > 0) {
      const names = dirtyTabs.map((t) => t.title).slice(0, 5).join(", ");
      const more = dirtyTabs.length > 5 ? ` (+${dirtyTabs.length - 5} more)` : "";
      const yes = await ask(
        `You have ${dirtyTabs.length} unsaved tab${dirtyTabs.length === 1 ? "" : "s"} (${names}${more}). Exit without saving?`,
        { title: "Unsaved Changes", kind: "warning" },
      );
      if (!yes) return;
    }
    try {
      await getCurrentWindow().close();
    } catch {
      window.close();
    }
  }

  async function handleSaveFileAs() {
    const tab = tabsStore.getActive();
    if (!tab) return;
    const savePath = await saveDialog({
      filters: [
        { name: "Markdown", extensions: ["md"] },
        { name: "Plain Text", extensions: ["txt"] },
        { name: "Encrypted Note", extensions: ["tildex-enc"] },
      ],
    });
    if (!savePath) return;
    saveStatus = "saving";
    try {
      await invoke("approve_path", { path: savePath, isDir: false });
      await invoke("write_file", { path: savePath, content: tab.content });
      tabsStore.markSaved(tab.id, savePath);
      await invoke("add_recent_file", { filePath: savePath });
      recentFiles = await invoke<string[]>("get_recent_files").catch(() => recentFiles);
      await invoke("delete_recovery", { filePath: savePath });
      invoke("save_snapshot", { filePath: savePath, content: tab.content }).catch(() => {});
      await mirrorToSyncFolder(savePath, tab.content);
      await runOnSavePlugins($settings.plugins, makePluginContext());
      if ($workspace.folderPath) workspaceIndex.refresh($workspace.folderPath);
      saveStatus = "saved";
    } catch (e) {
      toast.error(`Save failed: ${e}`);
      saveStatus = "unsaved";
    }
    queueSessionSave();
  }

  async function handleOpenFolder() {
    const selected = await openDialog({ directory: true, multiple: false });
    if (!selected || Array.isArray(selected)) return;
    const p = selected as string;
    await openWorkspaceFolder(p);
  }

  async function openWorkspaceFolder(p: string) {
    await workspace.openFolder(p);
    await buildWorkspaceFiles(p);
    settings.update((s) => ({
      ...s,
      savedWorkspaces: [p, ...s.savedWorkspaces.filter((w) => w !== p)].slice(0, 10),
    }));
    queueSessionSave();
  }

  async function buildWorkspaceFiles(folderPath: string) {
    try {
      const paths = await invoke<string[]>("list_markdown_files", { folder: folderPath });
      const normRoot = folderPath.replace(/[\\/]+$/, "");
      workspaceFiles = paths.map((p) => {
        const name = p.split(/[\\/]/).pop() ?? p;
        const rel = p.startsWith(normRoot)
          ? p.slice(normRoot.length).replace(/^[\\/]/, "")
          : p;
        return { name, path: p, relativePath: rel };
      });
    } catch {}
    workspaceIndex.refresh(folderPath);
  }

  async function handleOpenWikiLink(target: string) {
    const norm = target.replace(/\.(md|markdown|mdown)$/i, "").trim().toLowerCase();
    const match = $workspaceIndex.notes.find(
      (n) =>
        n.name.toLowerCase() === norm ||
        n.relative_path.replace(/\\/g, "/").replace(/\.(md|markdown|mdown)$/i, "").toLowerCase() === norm
    ) ?? workspaceFiles.find(
      (f) => f.name.replace(/\.(md|markdown|mdown)$/i, "").toLowerCase() === norm
    );

    if (match) {
      await handleOpenFile(match.path);
      return;
    }

    const folder = $workspace.folderPath;
    if (folder) {
      toast.info(`Note "${target}.md" not found`, {
        duration: 7000,
        actionLabel: "Create Note",
        onAction: async () => {
          await handleCreateFile({ parentDir: folder, name: `${target}.md` });
        },
      });
    } else {
      toast.warning(`Open a folder workspace to resolve [[${target}]]`);
    }
  }

  function toggleSecondaryPane() {
    if (secondaryTabId) {
      secondaryTabId = null;
      return;
    }
    const other = tabs.find((t) => t.id !== activeId);
    if (other) {
      secondaryTabId = other.id;
    } else {
      const created = tabsStore.newTab();
      secondaryTabId = created.id;
    }
  }

  async function refreshWorkspace() {
    await workspace.refresh();
    await sidebarRef?.reloadExpandedDirs();
    if ($workspace.folderPath) {
      await buildWorkspaceFiles($workspace.folderPath);
    }
  }

  function joinChildPath(dir: string, name: string): string {
    const sep = dir.includes("\\") ? "\\" : "/";
    return dir.replace(/[\\/]+$/, "") + sep + name;
  }

  async function handleCreateFile({ parentDir, name }: { parentDir: string; name: string }) {
    const trimmed = name.trim();
    if (!trimmed) return;
    const targetName = /\.[a-z0-9]+$/i.test(trimmed) ? trimmed : `${trimmed}.md`;
    const newPath = joinChildPath(parentDir, targetName);
    try {
      await invoke("create_file", { path: newPath });
      await refreshWorkspace();
      await handleOpenFile(newPath);
      toast.success(`Created ${targetName}`);
    } catch (e) {
      toast.error(`Failed to create file: ${e}`);
    }
  }

  async function handleCreateFolder({ parentDir, name }: { parentDir: string; name: string }) {
    const trimmed = name.trim();
    if (!trimmed) return;
    const newPath = joinChildPath(parentDir, trimmed);
    try {
      await invoke("create_directory", { path: newPath });
      await refreshWorkspace();
      toast.success(`Created folder ${trimmed}`);
    } catch (e) {
      toast.error(`Failed to create folder: ${e}`);
    }
  }

  async function handleRenameEntry({ oldPath, newName, isDir }: { oldPath: string; newName: string; isDir: boolean }) {
    const trimmed = newName.trim();
    if (!trimmed) return;
    const parentDir = oldPath.replace(/[\\/][^\\/]+$/, "");
    const newPath = joinChildPath(parentDir, trimmed);
    if (newPath === oldPath) return;
    try {
      await invoke("rename_path", { oldPath, newPath });
      tabsStore.renamePath(oldPath, newPath, isDir);
      await refreshWorkspace();
      toast.success(`Renamed to ${trimmed}`);
    } catch (e) {
      toast.error(`Rename failed: ${e}`);
    }
  }

  async function handleDeleteEntry({ path, name, isDir }: { path: string; name: string; isDir: boolean }) {
    const yes = await ask(`Move ${isDir ? "folder" : "file"} "${name}" to Trash?`, {
      title: "Move to Trash",
      kind: "warning",
    });
    if (!yes) return;
    try {
      await invoke("trash_path", { path });
      tabsStore.handleDeletedPath(path, isDir);
      await refreshWorkspace();
      toast.info(`Moved "${name}" to Trash`);
    } catch (e) {
      toast.error(`Move to Trash failed: ${e}`);
    }
  }

  async function handleMoveEntry({ sourcePath, targetDir }: { sourcePath: string; targetDir: string }) {
    const name = sourcePath.split(/[\\/]/).pop();
    if (!name) return;
    const destPath = joinChildPath(targetDir, name);
    if (destPath === sourcePath || targetDir.startsWith(sourcePath)) return;
    try {
      await invoke("rename_path", { oldPath: sourcePath, newPath: destPath });
      tabsStore.renamePath(sourcePath, destPath, false);
      await refreshWorkspace();
      toast.success(`Moved ${name}`);
    } catch (e) {
      toast.error(`Move failed: ${e}`);
    }
  }

  async function mirrorToSyncFolder(filePath: string, content: string) {
    const syncDir = $settings.cloudSyncFolder.trim();
    if (!syncDir) return;
    const name = filePath.split(/[\\/]/).pop();
    if (!name) return;
    try {
      await invoke("approve_path", { path: syncDir, isDir: true });
      await invoke("write_file", { path: joinChildPath(syncDir, name), content });
    } catch {}
  }

  function makePluginContext(): PluginApiContext {
    return {
      getContent: () => tabsStore.getActive()?.content ?? "",
      setContent: (text: string) => {
        if (!activeId) return;
        tabsStore.updateContent(activeId, text);
        editorRef?.setContent(text);
      },
      insertText: (text: string) => {
        editorRef?.insertText(text);
      },
      getFilePath: () => tabsStore.getActive()?.filePath ?? null,
      notify: (msg: string) => toast.info(msg),
    };
  }

  async function handleRunPlugin(plugin: PluginItem) {
    try {
      await runPluginCode(plugin, makePluginContext());
    } catch (e) {
      toast.error(`Plugin error: ${e}`);
    }
  }

  async function handleOpenDailyNote(dateIso: string) {
    const folder = $workspace.folderPath;
    if (!folder) {
      const content = `# Daily Note — ${dateIso}\n\n## Priorities\n\n- [ ] \n\n## Notes\n\n`;
      tabsStore.openTemplate(`${dateIso}.md`, content, false);
      editorRef?.setContent(content);
      return;
    }
    const existing = $workspaceIndex.notes.find((n) => n.name === dateIso);
    if (existing) {
      await handleOpenFile(existing.path);
      return;
    }
    const dailyDir = joinChildPath(folder, "daily");
    const target = joinChildPath(dailyDir, `${dateIso}.md`);
    try {
      await invoke("create_directory", { path: dailyDir }).catch(() => {});
      await invoke("write_file", {
        path: target,
        content: `# Daily Note — ${dateIso}\n\n## Top Priorities\n\n- [ ] \n\n## Notes & Scratchpad\n\n`,
      });
      await refreshWorkspace();
      await handleOpenFile(target);
      toast.success(`Created daily note ${dateIso}.md`);
    } catch (e) {
      toast.error(`Daily note failed: ${e}`);
    }
  }

  function handleReorderOutlineSection({ fromIndex, toIndex }: { fromIndex: number; toIndex: number }) {
    const tab = tabsStore.getActive();
    if (!tab) return;
    const lines = tab.content.split("\n");
    const headings: { level: number; lineIdx: number }[] = [];
    let inFence = false;
    for (let i = 0; i < lines.length; i++) {
      if (lines[i].trim().startsWith("```") || lines[i].trim().startsWith("~~~")) { inFence = !inFence; continue; }
      if (inFence) continue;
      const m = lines[i].match(/^(#{1,6})\s+/);
      if (m) headings.push({ level: m[1].length, lineIdx: i });
    }
    const fromH = headings[fromIndex];
    const toH = headings[toIndex];
    if (!fromH || !toH) return;

    let endLine = lines.length;
    for (let k = fromIndex + 1; k < headings.length; k++) {
      if (headings[k].level <= fromH.level) {
        endLine = headings[k].lineIdx;
        break;
      }
    }
    const sectionLines = lines.slice(fromH.lineIdx, endLine);
    const remaining = [...lines.slice(0, fromH.lineIdx), ...lines.slice(endLine)];
    const adjustedTarget = toH.lineIdx > fromH.lineIdx ? toH.lineIdx - sectionLines.length : toH.lineIdx;
    const nextLines = [
      ...remaining.slice(0, adjustedTarget),
      ...sectionLines,
      ...remaining.slice(adjustedTarget),
    ];
    const nextText = nextLines.join("\n");
    tabsStore.updateContent(tab.id, nextText);
    editorRef?.setContent(nextText);
    toast.success("Reordered section");
  }

  async function handleExportFormat(fmt: "docx" | "epub" | "latex") {
    const tab = tabsStore.getActive();
    if (!tab) return;
    const extMap = { docx: ["Word Document", "docx"], epub: ["EPUB E-Book", "epub"], latex: ["LaTeX Document", "tex"] } as const;
    const [label, ext] = extMap[fmt];
    const savePath = await saveDialog({ filters: [{ name: label, extensions: [ext] }] });
    if (!savePath) return;
    try {
      if (fmt === "latex") {
        await invoke("export_latex", { source: tab.content, outputPath: savePath, title: tab.title });
      } else if (fmt === "docx") {
        await invoke("export_docx", { source: tab.content, outputPath: savePath, title: tab.title });
      } else {
        await invoke("export_epub", { docId: tab.id, source: tab.content, outputPath: savePath, title: tab.title });
      }
      toast.success(`Exported ${ext.toUpperCase()} successfully!`);
    } catch (e) {
      toast.error(`Export failed: ${e}`);
    }
  }

  async function handleExportStaticSite() {
    const folder = $workspace.folderPath;
    if (!folder) {
      toast.warning("Open a folder workspace first.");
      return;
    }
    const outDir = await openDialog({ directory: true, multiple: false, title: "Select Static Site Output Folder" });
    if (!outDir || Array.isArray(outDir)) return;
    try {
      const count = await invoke<number>("export_static_site", {
        folder,
        outputDir: outDir,
        style: $settings.previewStyle,
      });
      toast.success(`Published ${count} pages to ${outDir}`);
    } catch (e) {
      toast.error(`Static site export failed: ${e}`);
    }
  }

  async function handleImportDocument() {
    const selected = await openDialog({
      multiple: false,
      filters: [{ name: "Documents", extensions: ["docx", "html", "htm", "enex", "txt"] }],
    });
    if (!selected || Array.isArray(selected)) return;
    try {
      const res = await invoke<{ title: string; markdown: string }>("import_document", { path: selected });
      tabsStore.openTemplate(res.title, res.markdown, false);
      editorRef?.setContent(res.markdown);
      toast.success(`Imported ${res.title}`);
    } catch (e) {
      toast.error(`Import failed: ${e}`);
    }
  }

  function startPomodoro(mode: "work" | "break") {
    pomoMode = mode;
    pomoSecondsLeft = mode === "work" ? 25 * 60 : 5 * 60;
    pomoRunning = true;
    if (pomoInterval) clearInterval(pomoInterval);
    pomoInterval = setInterval(() => {
      if (!pomoRunning) return;
      if (pomoSecondsLeft <= 1) {
        pomoRunning = false;
        if (pomoInterval) clearInterval(pomoInterval);
        pomoInterval = null;
        toast.success(pomoMode === "work" ? "Pomodoro focus session complete!" : "Break finished!");
        pomoSecondsLeft = 0;
      } else {
        pomoSecondsLeft--;
      }
    }, 1000);
  }

  function toggleVoiceDictation() {
    if (dictating && speechRec) {
      speechRec.stop?.();
      dictating = false;
      toast.info("Stopped dictation");
      return;
    }
    const Ctor = (window as any).SpeechRecognition || (window as any).webkitSpeechRecognition;
    if (!Ctor) {
      toast.warning("Voice dictation (Web Speech API) is not supported in this runtime.");
      return;
    }
    try {
      const rec = new Ctor();
      rec.continuous = true;
      rec.interimResults = false;
      rec.onresult = (ev: any) => {
        const last = ev.results[ev.results.length - 1];
        const transcript = last?.[0]?.transcript;
        if (transcript) editorRef?.insertText(`${transcript} `);
      };
      rec.onerror = () => { dictating = false; };
      rec.onend = () => { dictating = false; };
      rec.start();
      speechRec = rec;
      dictating = true;
      toast.info("Listening for voice dictation…");
    } catch (e) {
      toast.error(`Voice dictation error: ${e}`);
    }
  }

  function openTableEditor() {
    tableEditorData = editorRef?.getTableAtCursor() ?? null;
    showTableEditor = true;
  }

  function openAiModal(customSelected?: string) {
    const sel = customSelected ?? editorRef?.getSelectedText() ?? "";
    aiHasSelection = sel.length > 0;
    aiSourceText = sel || activeTab?.content || "";
    showAi = true;
  }

  async function handleImagePaste(ext: string, bytes: number[]) {
    const tab = tabsStore.getActive();
    if (!tab) return;
    try {
      const relPath = await invoke<string>("save_image_asset", {
        docPath: tab.filePath,
        folderPath: $workspace.folderPath,
        ext,
        data: bytes,
      });
      editorRef?.insertText(`![image](${relPath})`);
      toast.success(`Saved image to ${relPath}`);
    } catch (e) {
      toast.error(`Failed to save image: ${e}`);
    }
  }

  async function handleImportDroppedImage(sourcePath: string) {
    const tab = tabsStore.getActive();
    if (!tab) return;
    try {
      const relPath = await invoke<string>("import_image_asset", {
        sourcePath,
        docPath: tab.filePath,
        folderPath: $workspace.folderPath,
      });
      const base = sourcePath.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") || "image";
      editorRef?.insertText(`![${base}](${relPath})`);
      toast.success(`Imported image to ${relPath}`);
    } catch (e) {
      toast.error(`Failed to import image: ${e}`);
    }
  }

  async function handleCopyHtml() {
    const tab = tabsStore.getActive();
    if (!tab) return;
    try {
      const html = await invoke<string>("render_html_body", {
        docId: tab.id,
        source: tab.content,
      });
      if (navigator.clipboard?.write && typeof ClipboardItem !== "undefined") {
        await navigator.clipboard.write([
          new ClipboardItem({
            "text/html": new Blob([html], { type: "text/html" }),
            "text/plain": new Blob([html], { type: "text/plain" }),
          }),
        ]);
      } else {
        await navigator.clipboard?.writeText(html);
      }
      toast.success("Copied rendered HTML to clipboard");
    } catch (e) {
      toast.error(`Copy HTML failed: ${e}`);
    }
  }

  function handleOpenTemplate(tpl: DocTemplate) {
    const content = tpl.build();
    tabsStore.openTemplate(tpl.suggestedName, content, false);
    editorRef?.setContent(content);
    queueSessionSave();
  }

  function handleOpenWelcome() {
    const content = getWelcomeMarkdown();
    tabsStore.openTemplate("Welcome to Tildex.md", content, false);
    editorRef?.setContent(content);
    queueSessionSave();
  }

  function handleOpenSampleShowcase() {
    const content = getSampleShowcaseMarkdown();
    tabsStore.openTemplate("Sample_Markdown_Showcase.md", content, false);
    editorRef?.setContent(content);
    queueSessionSave();
  }

  function handleOpenUserGuide() {
    const content = getUserGuideMarkdown();
    tabsStore.openTemplate("Tildex_User_Guide.md", content, false);
    editorRef?.setContent(content);
    queueSessionSave();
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
      toast.success("Exported HTML successfully!");
    } catch (e) {
      toast.error(`Export failed: ${e}`);
    }
  }

  function handlePrintPdf() {
    showPrintDialog = true;
  }

  async function executePrint(options: PrintOptions) {
    const marginMmMap = { narrow: 12, normal: 20, wide: 28 } as const;
    const marginMm = marginMmMap[options.margins];
    const chosenMargin = `${marginMm}mm`;
    const tabTitle = (activeTab?.title ?? "Document").replace(/["\\]/g, "");

    let pdfOutputPath: string | null = null;
    if (options.mode === "pdf") {
      const baseName = tabTitle.replace(/\.(md|markdown|mdown|txt|tildex-enc)$/i, "") || "Document";
      const chosen = await saveDialog({
        defaultPath: `${baseName}.pdf`,
        filters: [{ name: "PDF Document", extensions: ["pdf"] }],
      });
      if (!chosen) return;
      pdfOutputPath = chosen;
    }

    const prev = $settings.viewMode;
    settings.update(s => ({ ...s, viewMode: "preview" }));
    await tick();

    const previewContentEl = document.querySelector<HTMLElement>(".preview-area .preview-content");
    let rethemedMermaid = false;
    if (options.forceLightPaper && previewContentEl && isDark) {
      await rethemeMermaid(previewContentEl, false);
      rethemedMermaid = true;
    }

    const printStyleEl = document.createElement("style");
    printStyleEl.id = "tildex-dynamic-print";
    printStyleEl.textContent = `
      @media print {
        @page {
          size: ${options.pageSize};
          margin: ${chosenMargin};
          ${!options.includeBrowserHeaders ? `
            @top-left { content: ""; }
            @top-center { content: ""; }
            @top-right { content: ""; }
            @bottom-left { content: ""; }
            @bottom-center { content: ""; }
            @bottom-right { content: ""; }
          ` : ""}
        }
        #app .preview-pane .front-matter {
          margin: 0 0 16px !important;
          padding: 10px 14px !important;
        }
        ${options.forceLightPaper ? `
          :root, html, body {
            --color-bg: #ffffff !important;
            --color-surface: #f6f8fa !important;
            --color-surface-elevated: #ffffff !important;
            --color-text: #1f2328 !important;
            --color-text-secondary: #57606a !important;
            --color-muted: #57606a !important;
            --color-preview-bg: #ffffff !important;
            --color-preview-text: #1f2328 !important;
            --color-code-bg: #f1f3f5 !important;
            --color-pre-bg: #f6f8fa !important;
            --color-border: #d0d7de !important;
            --color-quote-border: #d0d7de !important;
            --color-table-border: #d0d7de !important;
            --color-th-bg: #f6f8fa !important;
            --color-tr-even: #f9fafb !important;
            background: #ffffff !important;
            color: #1f2328 !important;
            -webkit-print-color-adjust: exact;
            print-color-adjust: exact;
          }
          .app, .main-area, .split-container, .preview-area, .preview-pane, .preview-content {
            background: #ffffff !important;
            color: #1f2328 !important;
          }
          #app .preview-pane .preview-content .code-block-wrapper,
          #app .preview-pane .preview-content .code-block-wrapper pre,
          #app .preview-pane .preview-content pre,
          #app .preview-pane .preview-content pre.code-block {
            background: #f6f8fa !important;
            color: #1f2328 !important;
            border-color: #d0d7de !important;
          }
          #app .preview-pane .preview-content .code-block-wrapper {
            border: 1px solid #d0d7de !important;
          }
          #app .preview-pane .preview-content .code-block-header {
            background: #eaeef2 !important;
            color: #57606a !important;
            border-bottom: 1px solid #d0d7de !important;
          }
          #app .preview-pane .preview-content pre.code-block code {
            color: #24292f !important;
          }
          #app .preview-pane .preview-content pre.code-block code span {
            filter: brightness(0.42) contrast(1.45);
          }
          #app .preview-pane .front-matter,
          #app .preview-pane .preview-content .markdown-toc {
            background: #f6f8fa !important;
            color: #1f2328 !important;
            border-color: #d0d7de !important;
          }
          #app .preview-pane .front-matter th {
            color: #57606a !important;
          }
          #app .preview-pane .front-matter td {
            color: #1f2328 !important;
          }
          #app .preview-pane .preview-content input[type="checkbox"] {
            accent-color: #0969da !important;
            -webkit-print-color-adjust: exact;
            print-color-adjust: exact;
          }
          #app .preview-pane .preview-content .callout-note { background: #f0f6fc !important; color: #1f2328 !important; }
          #app .preview-pane .preview-content .callout-tip { background: #dafbe1 !important; color: #1f2328 !important; }
          #app .preview-pane .preview-content .callout-important { background: #fbefff !important; color: #1f2328 !important; }
          #app .preview-pane .preview-content .callout-warning { background: #fff8c5 !important; color: #1f2328 !important; }
          #app .preview-pane .preview-content .callout-caution { background: #ffebe9 !important; color: #1f2328 !important; }
          #app .preview-pane .preview-content .callout-note .callout-title { color: #0969da !important; }
          #app .preview-pane .preview-content .callout-tip .callout-title { color: #1a7f37 !important; }
          #app .preview-pane .preview-content .callout-important .callout-title { color: #8250df !important; }
          #app .preview-pane .preview-content .callout-warning .callout-title { color: #9a6700 !important; }
          #app .preview-pane .preview-content .callout-caution .callout-title { color: #cf222e !important; }
        ` : ""}
        #app .preview-pane .preview-content {
          font-size: ${Math.round(15.5 * options.scale)}px !important;
          max-width: none !important;
        }
        #app .preview-pane .preview-content .task-list-item,
        #app .preview-pane .preview-content li:has(> input[type="checkbox"]) {
          list-style: none !important;
        }
        ${options.includeHeader ? `
          .print-page-body::before {
            content: "${tabTitle}";
            display: block;
            font-size: 11px;
            color: #6b7280;
            border-bottom: 1px solid #e5e7eb;
            padding: 0 0 6px;
            margin-bottom: 14px;
          }
        ` : ""}
      }
    `;
    document.head.appendChild(printStyleEl);

    const cleanup = () => {
      printStyleEl.remove();
      if (rethemedMermaid && previewContentEl) {
        void rethemeMermaid(previewContentEl, isDark);
      }
      settings.update(s => ({ ...s, viewMode: prev }));
      window.removeEventListener("afterprint", cleanup);
    };

    if (pdfOutputPath) {
      await new Promise((r) => setTimeout(r, 150));
      let fellBackToPrint = false;
      try {
        await invoke("export_webview_pdf", {
          outputPath: pdfOutputPath,
          pageSize: options.pageSize,
          marginMm,
          includeBrowserHeaders: options.includeBrowserHeaders,
          title: tabTitle,
        });
        toast.success(`Exported PDF: ${pdfOutputPath.split(/[\\/]/).pop()}`);
      } catch (e) {
        const msg = String(e);
        if (msg.includes("only supported on Windows")) {
          fellBackToPrint = true;
          window.addEventListener("afterprint", cleanup);
          window.print();
          setTimeout(() => { if (printStyleEl.isConnected) cleanup(); }, 1500);
          return;
        }
        toast.error(`PDF export failed: ${msg}`);
      } finally {
        if (!fellBackToPrint && printStyleEl.isConnected) {
          cleanup();
        }
      }
      return;
    }

    window.addEventListener("afterprint", cleanup);

    setTimeout(() => {
      window.print();
      setTimeout(() => {
        if (printStyleEl.isConnected) cleanup();
      }, 1500);
    }, 150);
  }

  // ── Find / Replace ────────────────────────────────────────────────────────

  function handleQueryChange(detail: FindOptions) {
    if (editorRef) {
      findMatchInfo = editorRef.updateSearch(detail);
    }
  }

  function handleFind(detail: FindOptions & { direction: "next" | "prev" }) {
    if (editorRef) {
      findMatchInfo = editorRef.triggerFind(detail);
    }
  }

  function handleReplace(detail: FindOptions & { replacement: string }) {
    if (editorRef) {
      findMatchInfo = editorRef.triggerReplace(detail);
    }
  }

  function handleReplaceAll(detail: FindOptions & { replacement: string }) {
    if (editorRef) {
      findMatchInfo = editorRef.triggerReplaceAll(detail);
    }
  }

  // ── Keyboard shortcuts ────────────────────────────────────────────────────

  function formatShortcutEvent(e: KeyboardEvent): string {
    const parts: string[] = [];
    if (e.ctrlKey || e.metaKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");
    parts.push(e.key.length === 1 ? e.key.toUpperCase() : e.key);
    return parts.join("+");
  }

  function matchesShortcut(e: KeyboardEvent, name: string, fallback: () => boolean): boolean {
    const custom = $settings.customShortcuts[name];
    if (custom) {
      return formatShortcutEvent(e).toLowerCase() === custom.toLowerCase();
    }
    return fallback();
  }

  function handleKeydown(e: KeyboardEvent) {
    const ctrl = e.ctrlKey || e.metaKey;
    if (!import.meta.env.DEV) {
      const lower = e.key.toLowerCase();
      if (
        e.key === "F5" ||
        e.key === "F12" ||
        (ctrl && !e.altKey && lower === "r") ||
        (ctrl && e.shiftKey && lower === "i")
      ) {
        e.preventDefault();
        return;
      }
    }
    if (matchesShortcut(e, "newTab", () => ctrl && !e.shiftKey && e.key === "t")) { e.preventDefault(); tabsStore.newTab(); queueSessionSave(); return; }
    if (matchesShortcut(e, "save", () => ctrl && !e.shiftKey && e.key === "s")) { e.preventDefault(); handleSaveFile(); return; }
    if (matchesShortcut(e, "quickOpen", () => ctrl && !e.shiftKey && e.key === "p")) { e.preventDefault(); showQuickOpen = true; return; }
    if (matchesShortcut(e, "palette", () => ctrl && e.shiftKey && e.key === "P")) { e.preventDefault(); showPalette = true; return; }
    if (matchesShortcut(e, "presentation", () => false)) { e.preventDefault(); showPresentation = true; return; }

    if (ctrl && !e.shiftKey && e.key === "o") { e.preventDefault(); handleOpenFile(); }
    if (ctrl && e.shiftKey && e.key === "S") { e.preventDefault(); handleSaveFileAs(); }
    if (ctrl && !e.shiftKey && e.key === "w") { e.preventDefault(); if (activeId) closeTabWithConfirm(activeId); }
    if (ctrl && !e.shiftKey && e.key === "e") { e.preventDefault(); cycleViewMode(); }
    if (ctrl && e.key === "\\") { e.preventDefault(); settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible })); }
    if (e.key === "F11") { e.preventDefault(); settings.update(s => ({ ...s, zenMode: !s.zenMode })); }
    if (ctrl && !e.shiftKey && e.key === "f") { e.preventDefault(); showFind = !showFind; showFindInFolder = false; }
    if (ctrl && e.shiftKey && e.key === "F") { e.preventDefault(); showFindInFolder = !showFindInFolder; showFind = false; }
    if (ctrl && e.shiftKey && e.key === ",") { e.preventDefault(); showSettings = true; }
    if ((ctrl && !e.shiftKey && e.key === "/") || e.key === "F1") {
      e.preventDefault();
      showShortcuts = !showShortcuts;
    }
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

    // Sync floating mini preview only when open
    if (miniPreviewOpen) {
      emit("mini-preview-sync", {
        docId: activeId,
        content: text,
        filePath: activeTab?.filePath ?? null,
        previewStyle: $settings.previewStyle,
        isDark,
      }).catch(() => {});
    }

    // Capture debounced Undo Timeline checkpoint
    if (checkpointTimer) clearTimeout(checkpointTimer);
    const tabId = activeId;
    checkpointTimer = setTimeout(() => {
      const list = undoCheckpointsMap.get(tabId) ?? [];
      if (list.length === 0 || list[list.length - 1].content !== text) {
        const nextList = [
          ...list,
          { id: Date.now(), timestamp: Date.now(), content: text, lineCount: text.split("\n").length },
        ].slice(-40);
        const nextMap = new Map(undoCheckpointsMap);
        nextMap.set(tabId, nextList);
        undoCheckpointsMap = nextMap;
      }
    }, 3000);

    // Debounced auto-save for already-saved files on disk
    if (autoSaveTimer) clearTimeout(autoSaveTimer);
    if ($settings.autoSave && activeTab?.filePath) {
      const delay = Math.max(500, $settings.autoSaveDelayMs || 1500);
      autoSaveTimer = setTimeout(() => {
        saveTabById(tabId);
      }, delay);
    }
  }

  // ── Scroll sync ───────────────────────────────────────────────────────────

  function handleScroll(view: EditorView) {
    if (!$settings.scrollSync || !previewRef || $settings.viewMode !== "split") return;
    syncEditorToPreview(view, previewRef);
  }

  function handlePreviewScroll(el: HTMLElement) {
    if (!$settings.scrollSync || $settings.viewMode !== "split") return;
    const view = editorRef?.getView();
    if (!view) return;
    syncPreviewToEditor(el, view);
  }

  // ── Jump to line (from outline or find-in-folder) ─────────────────────────

  function jumpToLine(line: number) {
    editorRef?.jumpToLine(line);
  }

  // ── Theme & UI Appearance ─────────────────────────────────────────────────

  function applyAppearance() {
    const t = $settings.theme;
    const dark = t === "dark" || t === "high-contrast" || (t === "system" && systemDark);
    const accent = $settings.accentColor || "#3b82f6";
    const root = document.documentElement;
    root.classList.toggle("dark", dark);
    root.dataset.theme = t;
    root.dataset.density = $settings.uiDensity;
    root.dataset.frosted = $settings.frostedSidebar ? "true" : "false";
    root.dataset.reducedMotion = $settings.reducedMotion ? "true" : "false";
    root.style.setProperty("--ui-font-size", `${$settings.uiFontSize}px`);
    root.style.zoom = `${($settings.uiZoom || 100) / 100}`;
    root.style.setProperty("--color-accent", accent);
    root.style.setProperty("--color-accent-hover", accent);
    root.style.setProperty("--color-accent-subtle", `color-mix(in srgb, ${accent} 16%, transparent)`);
    root.style.setProperty("--color-cursor", accent);
  }

  $effect(() => {
    applyAppearance();
    if (!isMiniWindow && miniPreviewOpen && activeTab) {
      emit("mini-preview-sync", {
        docId: activeTab.id,
        content: activeTab.content,
        filePath: activeTab.filePath,
        previewStyle: $settings.previewStyle,
        isDark,
      }).catch(() => {});
    }
  });

  // ── Divider drag ──────────────────────────────────────────────────────────

  function startDrag(e: MouseEvent) { isDragging = true; e.preventDefault(); }
  function startSidebarDrag(e: MouseEvent) { isDraggingSidebar = true; e.preventDefault(); }

  function onMouseMove(e: MouseEvent) {
    if (isDraggingSidebar && mainAreaEl) {
      const rect = mainAreaEl.getBoundingClientRect();
      const px = Math.round(Math.max(160, Math.min(520, e.clientX - rect.left)));
      settings.update(s => ({ ...s, sidebarWidth: px }));
      return;
    }
    if (!isDragging || !splitContainer) return;
    const rect = splitContainer.getBoundingClientRect();
    const pct = Math.max(20, Math.min(80, ((e.clientX - rect.left) / rect.width) * 100));
    settings.update(s => ({ ...s, editorWidth: pct }));
  }

  function stopDrag() { isDragging = false; isDraggingSidebar = false; }

  // ── Command palette commands ──────────────────────────────────────────────

  const paletteCommands: Command[] = [
    { id: "new-tab",        label: "New Tab",                shortcut: "Ctrl+T",         action: () => tabsStore.newTab() },
    { id: "new-template",   label: "New from Template…",     shortcut: "",               action: () => { showTemplates = true; } },
    { id: "open-welcome",   label: "Open Welcome / Feature Tour", shortcut: "",          action: () => handleOpenWelcome() },
    { id: "open-sample",    label: "Open Sample Markdown Showcase", shortcut: "",        action: () => handleOpenSampleShowcase() },
    { id: "open-guide",     label: "Open Tildex User Guide",       shortcut: "",        action: () => handleOpenUserGuide() },
    { id: "open-file",      label: "Open File…",             shortcut: "Ctrl+O",         action: () => handleOpenFile() },
    { id: "open-folder",    label: "Open Folder…",           shortcut: "",               action: () => handleOpenFolder() },
    { id: "save",           label: "Save",                   shortcut: "Ctrl+S",         action: () => handleSaveFile() },
    { id: "save-as",        label: "Save As…",               shortcut: "Ctrl+Shift+S",   action: () => handleSaveFileAs() },
    { id: "copy-html",      label: "Copy Rendered HTML",     shortcut: "",               action: () => handleCopyHtml() },
    { id: "export-html",    label: "Export as HTML",         shortcut: "",               action: () => handleExportHtml() },
    { id: "export-docx",    label: "Export as Word (.docx)", shortcut: "",               action: () => handleExportFormat("docx") },
    { id: "export-epub",    label: "Export as EPUB (.epub)", shortcut: "",               action: () => handleExportFormat("epub") },
    { id: "export-latex",   label: "Export as LaTeX (.tex)", shortcut: "",               action: () => handleExportFormat("latex") },
    { id: "export-site",    label: "Publish Workspace as Static HTML Site…", shortcut: "", action: () => handleExportStaticSite() },
    { id: "import-doc",     label: "Import DOCX / HTML / ENEX / Text…", shortcut: "",    action: () => handleImportDocument() },
    { id: "export-pdf",     label: "Print / Export as PDF…", shortcut: "",               action: () => handlePrintPdf() },
    { id: "find",           label: "Find / Replace",         shortcut: "Ctrl+F",         action: () => { showFind = true; } },
    { id: "find-folder",    label: "Find in Folder",         shortcut: "Ctrl+Shift+F",   action: () => { showFindInFolder = true; } },
    { id: "quick-open",     label: "Quick Open File",        shortcut: "Ctrl+P",         action: () => { showQuickOpen = true; } },
    { id: "toggle-split",   label: "Cycle View Mode",        shortcut: "Ctrl+E",         action: () => cycleViewMode() },
    { id: "split-second",   label: "Toggle Side-by-Side Second File Pane", shortcut: "", action: () => toggleSecondaryPane() },
    { id: "mini-preview",   label: "Open Floating Mini-Preview Window", shortcut: "",     action: () => invoke("open_mini_preview").catch((e) => toast.error(String(e))) },
    { id: "toggle-sidebar", label: "Toggle Sidebar",         shortcut: "Ctrl+\\",        action: () => settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible })) },
    { id: "toggle-outline", label: "Inspector: Document Outline",    shortcut: "",          action: () => toggleInspectorTab("outline") },
    { id: "toggle-links",   label: "Inspector: Backlinks & Tags",    shortcut: "",          action: () => toggleInspectorTab("links") },
    { id: "toggle-inspector", label: "Toggle Right Inspector",       shortcut: "",          action: () => { inspectorTab = inspectorTab ? null : "outline"; } },
    { id: "graph-view",     label: "Knowledge Graph View",   shortcut: "",               action: () => { showGraph = true; } },
    { id: "daily-note",     label: "Open Today's Daily Note", shortcut: "",              action: () => { const d = new Date(); handleOpenDailyNote(`${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,"0")}-${String(d.getDate()).padStart(2,"0")}`); } },
    { id: "calendar-view",  label: "Daily Notes Calendar…",  shortcut: "",               action: () => { showCalendar = true; } },
    { id: "table-editor",   label: "Visual Table Editor…",   shortcut: "",               action: () => openTableEditor() },
    { id: "undo-timeline",  label: "Visual Undo Timeline…",  shortcut: "",               action: () => { showUndoTimeline = true; } },
    { id: "version-history",label: "Version History & Diff…", shortcut: "",              action: () => { showHistory = true; } },
    { id: "trash-view",     label: "Open Trash & Restore…",  shortcut: "",               action: () => { showTrash = true; } },
    { id: "git-panel",      label: "Git Status & Commit…",   shortcut: "",               action: () => { showGit = true; } },
    { id: "writing-stats",  label: "Writing Goals, Pomodoro & Readability…", shortcut: "", action: () => { showWritingStats = true; } },
    { id: "ai-assistant",   label: "AI Writing Assistant…",  shortcut: "",               action: () => openAiModal() },
    { id: "encrypt-note",   label: "Encrypt Note (AES-256-GCM)…", shortcut: "",          action: () => { encryptMode = "encrypt"; showEncrypt = true; } },
    { id: "decrypt-note",   label: "Decrypt Note…",          shortcut: "",               action: () => { encryptMode = "decrypt"; showEncrypt = true; } },
    { id: "plugins-mgr",    label: "Plugins & Hooks Manager…", shortcut: "",             action: () => { showPlugins = true; } },
    { id: "voice-dictate",  label: "Toggle Voice Dictation", shortcut: "",               action: () => toggleVoiceDictation() },
    { id: "line-up",        label: "Line: Move Line Up",     shortcut: "Alt+Up",         action: () => editorRef?.runLineOp("moveUp") },
    { id: "line-down",      label: "Line: Move Line Down",   shortcut: "Alt+Down",       action: () => editorRef?.runLineOp("moveDown") },
    { id: "line-dup",       label: "Line: Duplicate Line",   shortcut: "Shift+Alt+Down", action: () => editorRef?.runLineOp("duplicate") },
    { id: "line-del",       label: "Line: Delete Line",      shortcut: "",               action: () => editorRef?.runLineOp("delete") },
    { id: "line-join",      label: "Line: Join Lines",       shortcut: "Ctrl+J",         action: () => editorRef?.runLineOp("join") },
    { id: "line-sort",      label: "Lines: Sort Selected Lines A-Z", shortcut: "",       action: () => editorRef?.runLineOp("sort") },
    { id: "presentation",   label: "Presentation Mode (Slides)", shortcut: "",           action: () => { showPresentation = true; } },
    { id: "zen-mode",       label: "Toggle Zen Mode",        shortcut: "F11",            action: () => settings.update(s => ({ ...s, zenMode: !s.zenMode })) },
    { id: "live-preview",   label: "Toggle Live Preview (WYSIWYG-lite)", shortcut: "",   action: () => settings.update(s => ({ ...s, livePreview: !s.livePreview })) },
    { id: "typewriter",     label: "Toggle Typewriter Scrolling", shortcut: "",          action: () => settings.update(s => ({ ...s, typewriterMode: !s.typewriterMode })) },
    { id: "scroll-sync",    label: "Toggle Scroll Synchronization", shortcut: "",        action: () => settings.update(s => ({ ...s, scrollSync: !s.scrollSync })) },
    { id: "ribbon-labels",  label: "Toggle Ribbon Icon Labels", shortcut: "",            action: () => settings.update(s => ({ ...s, ribbonLabels: !s.ribbonLabels })) },
    { id: "focus-mode",     label: "Toggle Focus Mode (Dim Inactive)", shortcut: "",     action: () => settings.update(s => ({ ...s, focusMode: !s.focusMode })) },
    { id: "vim-mode",       label: "Keymap: Toggle Vim Mode", shortcut: "",              action: () => settings.update(s => ({ ...s, keymapMode: s.keymapMode === "vim" ? "default" : "vim" })) },
    { id: "emacs-mode",     label: "Keymap: Toggle Emacs Mode", shortcut: "",            action: () => settings.update(s => ({ ...s, keymapMode: s.keymapMode === "emacs" ? "default" : "emacs" })) },
    { id: "spell-check",    label: "Toggle Spell Check",     shortcut: "",               action: () => settings.update(s => ({ ...s, spellCheck: !s.spellCheck })) },
    { id: "settings",       label: "Open Settings",          shortcut: "Ctrl+Shift+,",   action: () => { showSettings = true; } },
    { id: "theme-light",    label: "Theme: Light",           action: () => settings.update(s => ({ ...s, theme: "light" })) },
    { id: "theme-dark",     label: "Theme: Dark",            action: () => settings.update(s => ({ ...s, theme: "dark" })) },
    { id: "theme-sepia",    label: "Theme: Sepia Paper",     action: () => settings.update(s => ({ ...s, theme: "sepia" })) },
    { id: "theme-hc",       label: "Theme: High Contrast",   action: () => settings.update(s => ({ ...s, theme: "high-contrast" })) },
    { id: "theme-system",   label: "Theme: System",          action: () => settings.update(s => ({ ...s, theme: "system" })) },
    { id: "preview-github", label: "Preview Style: GitHub",  action: () => settings.update(s => ({ ...s, previewStyle: "github" })) },
    { id: "preview-serif",  label: "Preview Style: Serif",   action: () => settings.update(s => ({ ...s, previewStyle: "serif" })) },
    { id: "preview-acad",   label: "Preview Style: Academic", action: () => settings.update(s => ({ ...s, previewStyle: "academic" })) },
    { id: "preview-notion", label: "Preview Style: Notion-like", action: () => settings.update(s => ({ ...s, previewStyle: "notion" })) },
    { id: "preview-news",   label: "Preview Style: Newspaper", action: () => settings.update(s => ({ ...s, previewStyle: "newspaper" })) },
    { id: "preview-min",    label: "Preview Style: Minimal", action: () => settings.update(s => ({ ...s, previewStyle: "minimal" })) },
    { id: "scheme-vivid",   label: "Syntax: Vivid High-Contrast", action: () => settings.update(s => ({ ...s, editorColorScheme: "vivid" })) },
    { id: "scheme-monokai", label: "Syntax: Monokai Pro",         action: () => settings.update(s => ({ ...s, editorColorScheme: "monokai" })) },
    { id: "scheme-solar",   label: "Syntax: Solar Amber",         action: () => settings.update(s => ({ ...s, editorColorScheme: "solar" })) },
    { id: "density-toggle", label: "Toggle Compact UI Density",   action: () => settings.update(s => ({ ...s, uiDensity: s.uiDensity === "compact" ? "comfortable" : "compact" })) },
    { id: "register-ctx",   label: "Add 'Open with Tildex' to Explorer Context Menu", action: async () => {
      try {
        await invoke("register_context_menu");
        toast.success("'Open with Tildex' context menu added for .md, .markdown, .mdown, and .txt files.");
      } catch (e) {
        toast.error(`Failed to register context menu: ${e}`);
      }
    } },
    { id: "unregister-ctx", label: "Remove 'Open with Tildex' from Explorer Context Menu", action: async () => {
      try {
        await invoke("unregister_context_menu");
        toast.info("'Open with Tildex' context menu removed.");
      } catch (e) {
        toast.error(`Failed to remove context menu: ${e}`);
      }
    } },
    { id: "shortcuts",     label: "Keyboard Shortcuts Cheatsheet", shortcut: "Ctrl+/", action: () => { showShortcuts = true; } },
    { id: "about",         label: "About Tildex",           action: () => { showAbout = true; } },
    { id: "close-tab",      label: "Close Tab",              shortcut: "Ctrl+W",         action: () => { if (activeId) closeTabWithConfirm(activeId); } },
  ];

  const allPaletteCommands = $derived([
    ...paletteCommands,
    ...$settings.plugins
      .filter((p) => p.enabled && p.hook === "command")
      .map((p) => ({
        id: `plugin-${p.id}`,
        label: `Plugin: ${p.name}`,
        action: () => handleRunPlugin(p),
      })),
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
  on:contextmenu={(e) => { e.preventDefault(); }}
/>

{#if isMiniWindow}
  <div class="mini-window">
    <PreviewPane
      docId={miniDoc.docId}
      content={miniDoc.content}
      filePath={miniDoc.filePath}
      previewStyle={miniDoc.previewStyle}
      isDark={miniDoc.isDark}
    />
  </div>
{:else}
<div class="app" class:zen={$settings.zenMode}>
  {#if !$settings.zenMode}
    <Toolbar
      viewMode={$settings.viewMode}
      isDirty={activeTab?.isDirty ?? false}
      fileName={activeTab?.title ?? ""}
      scrollSync={$settings.scrollSync}
      ribbonLabels={$settings.ribbonLabels}
      focusMode={$settings.focusMode}
      typewriterMode={$settings.typewriterMode}
      zenMode={$settings.zenMode}
      sidebarVisible={$settings.sidebarVisible}
      inspectorOpen={inspectorTab !== null}
      hasSplitPane={secondaryTab !== null}
      autoSave={$settings.autoSave}
      {recentFiles}
      {activeFormats}
      onformat={(d) => editorRef?.dispatchFormat(d.type)}
      onundo={() => editorRef?.triggerUndo()}
      onredo={() => editorRef?.triggerRedo()}
      onnewFile={() => tabsStore.newTab()}
      onopenTemplates={() => { showTemplates = true; }}
      onopenFile={() => handleOpenFile()}
      onopenFolder={handleOpenFolder}
      onopenRecent={(fp) => handleOpenFile(fp)}
      onsaveFile={handleSaveFile}
      onsaveFileAs={handleSaveFileAs}
      ontoggleAutoSave={() => settings.update(s => ({ ...s, autoSave: !s.autoSave }))}
      oncloseTab={() => { if (activeId) closeTabWithConfirm(activeId); }}
      onexitApp={handleExitApp}
      oncopyHtml={handleCopyHtml}
      onexportHtml={handleExportHtml}
      onexportDocx={() => handleExportFormat("docx")}
      onexportEpub={() => handleExportFormat("epub")}
      onexportLatex={() => handleExportFormat("latex")}
      onexportStaticSite={handleExportStaticSite}
      onprintPdf={handlePrintPdf}
      ontoggleSidebar={() => settings.update(s => ({ ...s, sidebarVisible: !s.sidebarVisible }))}
      onsetViewMode={(d) => settings.update(s => ({ ...s, viewMode: d.mode }))}
      ontoggleScrollSync={() => settings.update(s => ({ ...s, scrollSync: !s.scrollSync }))}
      ontoggleFocusMode={() => settings.update(s => ({ ...s, focusMode: !s.focusMode }))}
      ontoggleTypewriter={() => settings.update(s => ({ ...s, typewriterMode: !s.typewriterMode }))}
      ontoggleZenMode={() => settings.update(s => ({ ...s, zenMode: !s.zenMode }))}
      ontoggleInspector={() => { inspectorTab = inspectorTab ? null : "outline"; }}
      ontoggleSplitPane={toggleSecondaryPane}
      onopenFind={() => { showFind = true; showFindInFolder = false; }}
      onopenFindInFolder={() => { showFindInFolder = true; showFind = false; }}
      onopenTableEditor={openTableEditor}
      onopenHistory={() => { showHistory = true; }}
      onopenGit={() => { showGit = true; }}
      onopenGraph={() => { showGraph = true; }}
      onopenCalendar={() => { showCalendar = true; }}
      onopenStats={() => { showWritingStats = true; }}
      onopenAi={() => openAiModal()}
      onopenEncrypt={() => { encryptMode = "encrypt"; showEncrypt = true; }}
      onopenUndoTimeline={() => { showUndoTimeline = true; }}
      onopenTrash={() => { showTrash = true; }}
      onopenPlugins={() => { showPlugins = true; }}
      onstartPresentation={() => { showPresentation = true; }}
      onopenSettings={() => { showSettings = true; }}
      onopenPalette={() => { showPalette = true; }}
      onopenWelcome={handleOpenWelcome}
      onopenSampleMarkdown={handleOpenSampleShowcase}
      onopenUserGuide={handleOpenUserGuide}
      onopenShortcuts={() => { showShortcuts = true; }}
      onopenAbout={() => { showAbout = true; }}
    />

    <TabBar
      {tabs}
      activeTabId={activeId}
      onselectTab={(d) => { activeTabId.set(d.id); editorRef?.setContent(tabs.find(t => t.id === d.id)?.content ?? ""); }}
      oncloseTab={(d) => closeTabWithConfirm(d.id)}
      oncloseOtherTabs={(d) => closeOtherTabsWithConfirm(d.id)}
      oncloseSavedTabs={closeSavedTabs}
      oncopyPath={(d) => copyFilePath(d.path)}
      onrevealInExplorer={(d) => revealFileInExplorer(d.path)}
      onnewTab={() => { tabsStore.newTab(); queueSessionSave(); }}
      onreorderTab={(d) => { tabsStore.reorderTab(d.fromIndex, d.toIndex); queueSessionSave(); }}
    />

    {#if $settings.showBreadcrumbs}
      <div class="breadcrumb-bar" aria-label="Document breadcrumbs">
        <span>{$workspace.folderPath ? $workspace.folderPath.split(/[\\/]/).pop() : "Scratchpad"}</span>
        <span class="bc-sep">›</span>
        <span class="bc-file">{activeTab?.filePath && $workspace.folderPath && activeTab.filePath.startsWith($workspace.folderPath) ? activeTab.filePath.slice($workspace.folderPath.length).replace(/^[\\/]/, "") : (activeTab?.title ?? "Untitled")}</span>
        <span class="bc-sep">·</span>
        <span>Ln {cursorLine}</span>
      </div>
    {/if}

    <div class="scroll-progress-track" aria-hidden="true">
      <div class="scroll-progress-fill" style="width: {scrollProgress}%"></div>
    </div>
  {/if}

  <div class="main-area" bind:this={mainAreaEl}>
    <!-- Left sidebar: file tree OR find-in-folder -->
    {#if $settings.sidebarVisible && !$settings.zenMode}
      {#if showFindInFolder}
        {#await lazyComp("FindInFolder", () => import("./lib/components/FindInFolder.svelte")) then FindInFolder}
          <FindInFolder
            visible={true}
            folderPath={$workspace.folderPath}
            width={$settings.sidebarWidth}
            onopen={async (d: { path: string; line: number }) => {
              await handleOpenFile(d.path);
              jumpToLine(d.line);
              showFindInFolder = false;
            }}
            onclose={() => { showFindInFolder = false; }}
          />
        {/await}
      {:else}
        <Sidebar
          bind:this={sidebarRef}
          folderPath={$workspace.folderPath}
          entries={$workspace.entries}
          loading={$workspace.loading}
          activeFilePath={activeTab?.filePath ?? null}
          {recentFiles}
          width={$settings.sidebarWidth}
          onopenFile={(d) => handleOpenFile(d.path)}
          onopenFolder={handleOpenFolder}
          onswitchWorkspace={(p) => openWorkspaceFolder(p)}
          onopenTemplates={() => { showTemplates = true; }}
          onopenTrash={() => { showTrash = true; }}
          oncreateFile={handleCreateFile}
          oncreateFolder={handleCreateFolder}
          onrenameEntry={handleRenameEntry}
          onmoveEntry={handleMoveEntry}
          ondeleteEntry={handleDeleteEntry}
          onrefresh={refreshWorkspace}
        />
      {/if}
      <button
        class="divider sidebar-divider"
        aria-label="Resize explorer sidebar. Use left/right arrow keys to adjust."
        onmousedown={startSidebarDrag}
        onkeydown={(e) => {
          if (e.key === "ArrowLeft") settings.update(s => ({ ...s, sidebarWidth: Math.max(160, (s.sidebarWidth || 240) - 12) }));
          if (e.key === "ArrowRight") settings.update(s => ({ ...s, sidebarWidth: Math.min(520, (s.sidebarWidth || 240) + 12) }));
        }}
      ></button>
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
              matchInfo={findMatchInfo}
              onclose={() => { showFind = false; }}
              onqueryChange={handleQueryChange}
              onfind={handleFind}
              onreplace={handleReplace}
              onreplaceAll={handleReplaceAll}
              onpreviewReplace={(d) => editorRef?.getReplacePreview(d) ?? []}
            />
            <EditorPane
              bind:this={editorRef}
              content={activeTab?.content ?? ""}
              settings={$settings}
              {isDark}
              {isPlainText}
              onChange={handleContentChange}
              onFormatsChange={(f) => { activeFormats = f; }}
              onCursorChange={(l, c, sel, lines, selWords = 0) => {
                cursorLine = l;
                cursorCol = c;
                selectionCount = sel;
                selectionWords = selWords;
                editorLineCount = lines;
              }}
              onScroll={handleScroll}
              onscrollProgress={(pct) => { scrollProgress = pct; }}
              onImagePaste={handleImagePaste}
              onAiRewrite={(sel) => openAiModal(sel)}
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
              filePath={activeTab.filePath}
              previewStyle={$settings.previewStyle}
              previewWidth={$settings.previewWidth}
              customCss={$settings.customCss}
              {isDark}
              {isPlainText}
              oneditPlainText={() => settings.update(s => ({ ...s, viewMode: s.viewMode === "preview" ? "split" : "editor" }))}
              oncopyHtml={handleCopyHtml}
              onprintPdf={handlePrintPdf}
              onjumpToLine={(d) => jumpToLine(d.line)}
              ontoggleTask={(d) => editorRef?.toggleTaskAt(d.lineStart, d.lineEnd, d.indexInBlock, d.checked)}
              onopenWikiLink={(d) => handleOpenWikiLink(d.target)}
              onscrollProgress={(pct) => { scrollProgress = pct; }}
              onpreviewScroll={handlePreviewScroll}
            />
          {/if}
        </div>
      {/if}

      <!-- Side-by-side secondary file pane -->
      {#if secondaryTab && !$settings.zenMode}
        <div class="secondary-pane" role="region" aria-label="Secondary File Pane">
          <div class="secondary-header">
            <select
              value={secondaryTab.id}
              aria-label="Select document for secondary pane"
              onchange={(e) => {
                const id = (e.target as HTMLSelectElement).value;
                secondaryTabId = id;
                const found = tabs.find((t) => t.id === id);
                if (found) secondaryEditorRef?.setContent(found.content);
              }}
            >
              {#each tabs as t (t.id)}
                <option value={t.id}>{t.title}{t.isDirty ? " •" : ""}</option>
              {/each}
            </select>
            <div class="secondary-actions">
              <button
                type="button"
                class:active={secondaryMode === "editor"}
                onclick={() => { secondaryMode = "editor"; }}
              >Edit</button>
              <button
                type="button"
                class:active={secondaryMode === "preview"}
                onclick={() => { secondaryMode = "preview"; }}
              >Preview</button>
              <button type="button" title="Close split pane" aria-label="Close split pane" onclick={() => { secondaryTabId = null; }}>×</button>
            </div>
          </div>
          <div class="secondary-body">
            {#if secondaryMode === "editor"}
              <EditorPane
                bind:this={secondaryEditorRef}
                content={secondaryTab.content}
                settings={$settings}
                {isDark}
                onChange={(txt) => {
                  tabsStore.updateContent(secondaryTab.id, txt);
                  if (secondaryTab.id === activeId) editorRef?.setContent(txt);
                  queueSessionSave();
                }}
                onCursorChange={() => {}}
              />
            {:else}
              <PreviewPane
                docId={`sec-${secondaryTab.id}`}
                content={secondaryTab.content}
                filePath={secondaryTab.filePath}
                previewStyle={$settings.previewStyle}
                previewWidth={$settings.previewWidth}
                customCss={$settings.customCss}
                {isDark}
                onopenWikiLink={(d) => handleOpenWikiLink(d.target)}
              />
            {/if}
          </div>
        </div>
      {/if}

      <!-- Outline sidebar -->
      <!-- Unified Dockable Right Inspector -->
      {#if inspectorTab && !$settings.zenMode}
        {#await lazyComp("RightInspector", () => import("./lib/components/RightInspector.svelte")) then RightInspector}
          <RightInspector
            activeTab={inspectorTab}
            content={activeTab?.content ?? ""}
            {cursorLine}
            filePath={activeTab?.filePath ?? null}
            title={activeTab?.title ?? "Untitled"}
            folderPath={$workspace.folderPath}
            {wordCount}
            docWordGoal={$settings.docWordGoal}
            {pomoRunning}
            {pomoSecondsLeft}
            {pomoMode}
            onselectTab={(t: InspectorTab) => { inspectorTab = t; }}
            onclose={() => { inspectorTab = null; }}
            onjump={(d: { line: number }) => jumpToLine(d.line)}
            onreorderSection={handleReorderOutlineSection}
            onopenFile={async (d: { path: string; line?: number }) => {
              await handleOpenFile(d.path);
              if (d.line !== undefined) jumpToLine(d.line);
            }}
            onopenWikiLink={handleOpenWikiLink}
            onrefreshIndex={() => workspaceIndex.refresh($workspace.folderPath)}
            onopenFullGit={() => { showGit = true; }}
            onopenFullHistory={() => { showHistory = true; }}
            onopenFullStats={() => { showWritingStats = true; }}
            onStartPomo={startPomodoro}
            onPausePomo={() => { pomoRunning = false; }}
            onResetPomo={() => { pomoRunning = false; pomoMode = "work"; pomoSecondsLeft = 25 * 60; }}
          />
        {/await}
      {/if}
    </div>
  </div>

  {#if !$settings.zenMode}
    {@const pomoDisplay = pomoRunning || pomoSecondsLeft < 25 * 60 ? `${String(Math.floor(pomoSecondsLeft / 60)).padStart(2, "0")}:${String(pomoSecondsLeft % 60).padStart(2, "0")}` : null}
    <StatusBar
      line={cursorLine}
      col={cursorCol}
      {wordCount}
      {charCount}
      {lineCount}
      {selectionCount}
      {selectionWords}
      docWordGoal={$settings.docWordGoal}
      {pomoDisplay}
      {saveStatus}
      filePath={activeTab?.filePath ?? null}
      {isPlainText}
      onSwitchToEdit={() => {
        if ($settings.viewMode === "preview") settings.update(s => ({ ...s, viewMode: "split" }));
      }}
      onOpenStats={() => { showWritingStats = true; }}
    />
  {/if}
  {#if isFileDragOver}
    <div class="drop-overlay" aria-hidden="true">
      <div class="drop-box">Drop Markdown or image file</div>
    </div>
  {/if}
</div>

<ToastContainer />

<!-- Overlays (lazy-loaded on first open to minimize startup bundle cost) -->
{#if showSettings}
  {#await lazyComp("SettingsPanel", () => import("./lib/components/SettingsPanel.svelte")) then SettingsPanel}
    <SettingsPanel
      visible={true}
      workspaceFolder={$workspace.folderPath}
      onclose={() => { showSettings = false; }}
      onopenAbout={() => { showAbout = true; }}
    />
  {/await}
{/if}
{#if showAbout}
  {#await lazyComp("AboutDialog", () => import("./lib/components/AboutDialog.svelte")) then AboutDialog}
    <AboutDialog visible={true} onclose={() => { showAbout = false; }} />
  {/await}
{/if}
{#if showPalette}
  {#await lazyComp("CommandPalette", () => import("./lib/components/CommandPalette.svelte")) then CommandPalette}
    <CommandPalette
      visible={true}
      commands={allPaletteCommands}
      onclose={() => { showPalette = false; }}
    />
  {/await}
{/if}
{#if showQuickOpen}
  {#await lazyComp("QuickOpen", () => import("./lib/components/QuickOpen.svelte")) then QuickOpen}
    <QuickOpen
      visible={true}
      files={workspaceFiles}
      onselect={(d: { path: string }) => { handleOpenFile(d.path); showQuickOpen = false; }}
      onclose={() => { showQuickOpen = false; }}
    />
  {/await}
{/if}
{#if showTemplates}
  {#await lazyComp("TemplateModal", () => import("./lib/components/TemplateModal.svelte")) then TemplateModal}
    <TemplateModal
      visible={true}
      onselect={handleOpenTemplate}
      onclose={() => { showTemplates = false; }}
    />
  {/await}
{/if}
{#if showPrintDialog}
  {#await lazyComp("PrintDialog", () => import("./lib/components/PrintDialog.svelte")) then PrintDialog}
    <PrintDialog
      visible={true}
      docTitle={activeTab?.title ?? "Untitled"}
      onprint={executePrint}
      onclose={() => { showPrintDialog = false; }}
    />
  {/await}
{/if}
{#if showHistory}
  {#await lazyComp("HistoryModal", () => import("./lib/components/HistoryModal.svelte")) then HistoryModal}
    <HistoryModal
      visible={true}
      filePath={activeTab?.filePath ?? null}
      currentContent={activeTab?.content ?? ""}
      onrestore={(restored: string) => {
        if (!activeId) return;
        tabsStore.updateContent(activeId, restored);
        editorRef?.setContent(restored);
        saveStatus = "unsaved";
        toast.success("Restored snapshot to editor buffer");
      }}
      onclose={() => { showHistory = false; }}
    />
  {/await}
{/if}
{#if showGit}
  {#await lazyComp("GitPanel", () => import("./lib/components/GitPanel.svelte")) then GitPanel}
    <GitPanel
      visible={true}
      folderPath={$workspace.folderPath}
      onopenFile={(path: string) => { handleOpenFile(path); showGit = false; }}
      onclose={() => { showGit = false; }}
    />
  {/await}
{/if}
{#if showPresentation}
  {#await lazyComp("PresentationModal", () => import("./lib/components/PresentationModal.svelte")) then PresentationModal}
    <PresentationModal
      visible={true}
      content={activeTab?.content ?? ""}
      filePath={activeTab?.filePath ?? null}
      {isDark}
      onclose={() => { showPresentation = false; }}
    />
  {/await}
{/if}
{#if showTableEditor}
  {#await lazyComp("TableEditorModal", () => import("./lib/components/TableEditorModal.svelte")) then TableEditorModal}
    <TableEditorModal
      visible={true}
      initialTable={tableEditorData}
      onapply={(md: string, range: { from: number; to: number } | null) => {
        if (range) editorRef?.replaceRange(range.from, range.to, md);
        else editorRef?.insertText(`\n${md}\n`);
      }}
      onclose={() => { showTableEditor = false; }}
    />
  {/await}
{/if}
{#if showUndoTimeline}
  {#await lazyComp("UndoTimelineModal", () => import("./lib/components/UndoTimelineModal.svelte")) then UndoTimelineModal}
    <UndoTimelineModal
      visible={true}
      checkpoints={undoCheckpointsMap.get(activeId) ?? []}
      onrestore={(restored: string) => {
        if (!activeId) return;
        tabsStore.updateContent(activeId, restored);
        editorRef?.setContent(restored);
        saveStatus = "unsaved";
        toast.success("Restored session checkpoint");
      }}
      onclose={() => { showUndoTimeline = false; }}
    />
  {/await}
{/if}
{#if showTrash}
  {#await lazyComp("TrashModal", () => import("./lib/components/TrashModal.svelte")) then TrashModal}
    <TrashModal
      visible={true}
      onrestored={() => refreshWorkspace()}
      onclose={() => { showTrash = false; }}
    />
  {/await}
{/if}
{#if showGraph}
  {#await lazyComp("GraphModal", () => import("./lib/components/GraphModal.svelte")) then GraphModal}
    <GraphModal
      visible={true}
      activeFilePath={activeTab?.filePath ?? null}
      onopenFile={(path: string) => handleOpenFile(path)}
      onclose={() => { showGraph = false; }}
    />
  {/await}
{/if}
{#if showCalendar}
  {#await lazyComp("CalendarModal", () => import("./lib/components/CalendarModal.svelte")) then CalendarModal}
    <CalendarModal
      visible={true}
      onopenDaily={handleOpenDailyNote}
      onclose={() => { showCalendar = false; }}
    />
  {/await}
{/if}
{#if showWritingStats}
  {#await lazyComp("WritingStatsModal", () => import("./lib/components/WritingStatsModal.svelte")) then WritingStatsModal}
    <WritingStatsModal
      visible={true}
      content={activeTab?.content ?? ""}
      {wordCount}
      {pomoRunning}
      {pomoSecondsLeft}
      {pomoMode}
      onStartPomo={startPomodoro}
      onPausePomo={() => { pomoRunning = false; }}
      onResetPomo={() => { pomoRunning = false; pomoMode = "work"; pomoSecondsLeft = 25 * 60; }}
      onclose={() => { showWritingStats = false; }}
    />
  {/await}
{/if}
{#if showEncrypt}
  {#await lazyComp("EncryptModal", () => import("./lib/components/EncryptModal.svelte")) then EncryptModal}
    <EncryptModal
      visible={true}
      mode={encryptMode}
      content={activeTab?.content ?? ""}
      oncomplete={(out: string) => {
        if (!activeId) return;
        tabsStore.updateContent(activeId, out);
        editorRef?.setContent(out);
        saveStatus = "unsaved";
      }}
      onclose={() => { showEncrypt = false; }}
    />
  {/await}
{/if}
{#if showAi}
  {#await lazyComp("AiAssistantModal", () => import("./lib/components/AiAssistantModal.svelte")) then AiAssistantModal}
    <AiAssistantModal
      visible={true}
      sourceText={aiSourceText}
      hasSelection={aiHasSelection}
      onapply={(text: string, mode: "replace-selection" | "insert" | "replace-all") => {
        if (mode === "replace-selection") editorRef?.replaceSelection(text);
        else if (mode === "insert") editorRef?.insertText(text);
        else if (activeId) {
          tabsStore.updateContent(activeId, text);
          editorRef?.setContent(text);
        }
      }}
      onclose={() => { showAi = false; }}
    />
  {/await}
{/if}
{#if showPlugins}
  {#await lazyComp("PluginManagerModal", () => import("./lib/components/PluginManagerModal.svelte")) then PluginManagerModal}
    <PluginManagerModal
      visible={true}
      onrunPlugin={handleRunPlugin}
      onclose={() => { showPlugins = false; }}
    />
  {/await}
{/if}
{#if showShortcuts}
  {#await lazyComp("ShortcutsModal", () => import("./lib/components/ShortcutsModal.svelte")) then ShortcutsModal}
    <ShortcutsModal
      visible={true}
      onclose={() => { showShortcuts = false; }}
    />
  {/await}
{/if}
{/if}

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

  .mini-window {
    display: flex;
    flex-direction: column;
    height: 100vh;
    width: 100vw;
    overflow: hidden;
    background: var(--color-preview-bg);
  }

  .breadcrumb-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 3px 12px;
    font-size: 11px;
    color: var(--color-muted);
    background: var(--color-surface);
    border-bottom: 1px solid var(--color-border-subtle);
    white-space: nowrap;
    overflow: hidden;
  }

  .bc-sep { opacity: 0.55; }
  .bc-file { color: var(--color-text-secondary); font-weight: 500; overflow: hidden; text-overflow: ellipsis; }

  .scroll-progress-track {
    height: 2px;
    width: 100%;
    background: transparent;
    flex-shrink: 0;
  }

  .scroll-progress-fill {
    height: 100%;
    background: var(--color-accent);
    transition: width 80ms linear;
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

  .secondary-pane {
    flex: 42;
    min-width: 240px;
    border-left: 1px solid var(--color-border);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--color-bg);
  }

  .secondary-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 10px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-toolbar-bg);
  }

  .secondary-header select {
    flex: 1;
    min-width: 0;
    padding: 3px 6px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    background: var(--color-input-bg);
    color: var(--color-text);
    font-size: 12px;
  }

  .secondary-actions {
    display: flex;
    align-items: center;
    gap: 3px;
  }

  .secondary-actions button {
    padding: 2px 7px;
    border: 1px solid var(--color-border);
    border-radius: 4px;
    background: var(--color-surface);
    color: var(--color-muted);
    font-size: 11px;
    cursor: pointer;
  }

  .secondary-actions button.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    border-color: var(--color-accent);
  }

  .secondary-body {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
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

  @media print {
    :global(.toolbar),
    :global(.ribbon-shell),
    :global(.tab-bar),
    :global(.sidebar),
    :global(.status-bar),
    :global(.find-panel),
    :global(.right-inspector),
    :global(.outline-sidebar),
    :global(.knowledge-panel),
    .secondary-pane,
    .divider,
    .editor-area {
      display: none !important;
    }

    .app,
    .main-area,
    .split-container,
    .preview-area {
      display: block !important;
      height: auto !important;
      width: 100% !important;
      overflow: visible !important;
    }
  }
</style>
