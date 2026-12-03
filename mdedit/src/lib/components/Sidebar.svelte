<script lang="ts">
  import { workspace, type DirEntry } from "../stores/workspace";
  import { settings } from "../stores/settings";
  import ContextMenu, { type ContextMenuItem } from "./ContextMenu.svelte";

  interface Props {
    folderPath?: string | null;
    entries?: DirEntry[];
    loading?: boolean;
    activeFilePath?: string | null;
    recentFiles?: string[];
    width?: number;
    onopenFile?: (detail: { path: string }) => void;
    onopenFolder?: () => void;
    onswitchWorkspace?: (path: string) => void;
    onopenTemplates?: () => void;
    onopenTrash?: () => void;
    oncreateFile?: (detail: { parentDir: string; name: string }) => Promise<void> | void;
    oncreateFolder?: (detail: { parentDir: string; name: string }) => Promise<void> | void;
    onrenameEntry?: (detail: { oldPath: string; newName: string; isDir: boolean }) => Promise<void> | void;
    onmoveEntry?: (detail: { sourcePath: string; targetDir: string }) => Promise<void> | void;
    ondeleteEntry?: (detail: { path: string; name: string; isDir: boolean }) => Promise<void> | void;
    onrefresh?: () => Promise<void> | void;
  }

  let {
    folderPath = null,
    entries = [],
    loading = false,
    activeFilePath = null,
    recentFiles = [],
    width = 240,
    onopenFile,
    onopenFolder,
    onswitchWorkspace,
    onopenTemplates,
    onopenTrash,
    oncreateFile,
    oncreateFolder,
    onrenameEntry,
    onmoveEntry,
    ondeleteEntry,
    onrefresh,
  }: Props = $props();

  const LABEL_COLORS = ["#ef4444", "#f59e0b", "#10b981", "#3b82f6", "#a855f7", "#ec4899"];
  let dragSourcePath = $state<string | null>(null);
  let dragOverDir = $state<string | null>(null);

  function togglePin(path: string) {
    settings.update((s) => {
      const exists = s.pinnedFiles.includes(path);
      return {
        ...s,
        pinnedFiles: exists ? s.pinnedFiles.filter((p) => p !== path) : [path, ...s.pinnedFiles],
      };
    });
  }

  function setFileColor(path: string, color: string | null) {
    settings.update((s) => {
      const next = { ...s.fileColors };
      if (color) next[path] = color;
      else delete next[path];
      return { ...s, fileColors: next };
    });
  }

  let expanded = $state(new Set<string>());
  let children = $state(new Map<string, DirEntry[]>());

  // Inline create / rename state
  let creating: { parentDir: string; kind: "file" | "folder" } | null = $state(null);
  let createName = $state("");
  let createInput: HTMLInputElement | undefined = $state();

  let renaming: { path: string; isDir: boolean } | null = $state(null);
  let renameValue = $state("");
  let renameInput: HTMLInputElement | undefined = $state();

  // Right-click context menu
  let ctxMenu: { x: number; y: number; entry: DirEntry } | null = $state(null);

  $effect(() => {
    const _fp = folderPath;
    expanded = new Set();
    children = new Map();
  });

  export async function reloadExpandedDirs() {
    const nextChildren = new Map<string, DirEntry[]>();
    for (const dirPath of expanded) {
      const sub = await workspace.loadSubdir(dirPath);
      nextChildren.set(dirPath, sub);
    }
    children = nextChildren;
  }

  async function toggle(path: string) {
    const next = new Set(expanded);
    if (next.has(path)) {
      next.delete(path);
    } else {
      next.add(path);
      if (!children.has(path)) {
        const subEntries = await workspace.loadSubdir(path);
        const nextChildren = new Map(children);
        nextChildren.set(path, subEntries);
        children = nextChildren;
      }
    }
    expanded = next;
  }

  async function startCreate(parentDir: string, kind: "file" | "folder") {
    ctxMenu = null;
    renaming = null;
    if (folderPath && parentDir !== folderPath && !expanded.has(parentDir)) {
      await toggle(parentDir);
    }
    creating = { parentDir, kind };
    createName = kind === "file" ? "untitled.md" : "new-folder";
    setTimeout(() => {
      createInput?.focus();
      createInput?.select();
    }, 0);
  }

  async function submitCreate() {
    if (!creating) return;
    const name = createName.trim();
    const { parentDir, kind } = creating;
    creating = null;
    if (!name) return;
    if (kind === "file") {
      await oncreateFile?.({ parentDir, name });
    } else {
      await oncreateFolder?.({ parentDir, name });
    }
    await reloadExpandedDirs();
  }

  function startRename(entry: DirEntry) {
    ctxMenu = null;
    creating = null;
    renaming = { path: entry.path, isDir: entry.is_dir };
    renameValue = entry.name;
    setTimeout(() => {
      renameInput?.focus();
      renameInput?.select();
    }, 0);
  }

  async function submitRename() {
    if (!renaming) return;
    const newName = renameValue.trim();
    const { path, isDir } = renaming;
    renaming = null;
    if (!newName) return;
    await onrenameEntry?.({ oldPath: path, newName, isDir });
    await reloadExpandedDirs();
  }

  function openContextMenu(e: MouseEvent, entry: DirEntry) {
    e.preventDefault();
    e.stopPropagation();
    ctxMenu = { x: e.clientX, y: e.clientY, entry };
  }

  function parentOf(p: string): string {
    const idx = Math.max(p.lastIndexOf("/"), p.lastIndexOf("\\"));
    return idx >= 0 ? p.slice(0, idx) : folderPath ?? ".";
  }

  let pinnedCollapsed = $state(false);
  const visiblePinnedFiles = $derived.by(() => {
    const all = $settings.pinnedFiles;
    if (!folderPath) return all;
    const normWs = folderPath.replace(/[\\/]+$/, "").toLowerCase();
    return all.filter((p) => {
      const lp = p.toLowerCase();
      return lp.startsWith(normWs + "\\") || lp.startsWith(normWs + "/");
    });
  });

  const sidebarCtxItems = $derived.by((): ContextMenuItem[] => {
    const entry = ctxMenu?.entry;
    if (!entry) return [];
    const targetDir = entry.is_dir ? entry.path : parentOf(entry.path);
    const items: ContextMenuItem[] = [];
    if (!entry.is_dir) {
      items.push(
        { id: "open", label: "Open / Edit", icon: "open", action: () => onopenFile?.({ path: entry.path }) },
        {
          id: "pin",
          label: $settings.pinnedFiles.includes(entry.path) ? "Unpin Note" : "Pin Note",
          icon: "pin",
          action: () => togglePin(entry.path),
        },
        { divider: true }
      );
    }
    items.push(
      { id: "new-file", label: "New File…", icon: "file-plus", action: () => startCreate(targetDir, "file") },
      { id: "new-folder", label: "New Folder…", icon: "folder-plus", action: () => startCreate(targetDir, "folder") },
      { divider: true },
      { id: "rename", label: "Rename", shortcut: "F2", icon: "rename", action: () => startRename(entry) },
      {
        id: "copy-path",
        label: "Copy Path",
        icon: "path",
        action: () => { navigator.clipboard?.writeText(entry.path).catch(() => {}); },
      },
      { divider: true },
      {
        id: "trash",
        label: "Move to Trash",
        icon: "trash",
        danger: true,
        action: () => ondeleteEntry?.({ path: entry.path, name: entry.name, isDir: entry.is_dir }),
      }
    );
    return items;
  });

  const DEFAULT_DIR_CAP = 200;
  let dirRenderLimits = $state<Record<string, number>>({});
  function getDirCap(parentDir: string): number {
    return dirRenderLimits[parentDir] ?? DEFAULT_DIR_CAP;
  }
  function expandDirCap(parentDir: string) {
    dirRenderLimits = { ...dirRenderLimits, [parentDir]: getDirCap(parentDir) + DEFAULT_DIR_CAP };
  }
</script>

<svelte:window onclick={() => { ctxMenu = null; }} />

{#snippet createRow(depth: number)}
  {#if creating}
    <div class="inline-edit-row" style="padding-left: {depth * 14 + 12}px">
      <input
        bind:this={createInput}
        bind:value={createName}
        type="text"
        aria-label="New {creating.kind} name"
        onkeydown={(e) => {
          if (e.key === "Enter") submitCreate();
          if (e.key === "Escape") creating = null;
        }}
        onblur={submitCreate}
      />
    </div>
  {/if}
{/snippet}

{#snippet treeList(items: DirEntry[], depth: number, parentDir: string)}
  {@const cap = getDirCap(parentDir)}
  <ul class="file-tree" class:nested={depth > 0} role={depth === 0 ? "tree" : "group"} aria-label={depth === 0 ? "File tree" : undefined}>
    {#if creating && creating.parentDir === parentDir}
      <li>{@render createRow(depth)}</li>
    {/if}
    {#each items.slice(0, cap) as entry (entry.path)}
      <li
        role="treeitem"
        aria-selected={!entry.is_dir && entry.path === activeFilePath}
        aria-expanded={entry.is_dir ? expanded.has(entry.path) : undefined}
      >
        {#if renaming && renaming.path === entry.path}
          <div class="inline-edit-row" style="padding-left: {depth * 14 + 12}px">
            <input
              bind:this={renameInput}
              bind:value={renameValue}
              type="text"
              aria-label="Rename {entry.name}"
              onkeydown={(e) => {
                if (e.key === "Enter") submitRename();
                if (e.key === "Escape") renaming = null;
              }}
              onblur={submitRename}
            />
          </div>
        {:else if entry.is_dir}
          <div
            class="tree-row"
            class:drag-target={dragOverDir === entry.path}
            role="none"
            draggable={true}
            ondragstart={() => { dragSourcePath = entry.path; }}
            ondragover={(e) => { e.preventDefault(); dragOverDir = entry.path; }}
            ondragleave={() => { if (dragOverDir === entry.path) dragOverDir = null; }}
            ondrop={async (e) => {
              e.preventDefault();
              dragOverDir = null;
              if (dragSourcePath && dragSourcePath !== entry.path) {
                await onmoveEntry?.({ sourcePath: dragSourcePath, targetDir: entry.path });
              }
              dragSourcePath = null;
            }}
            oncontextmenu={(e) => openContextMenu(e, entry)}
          >
            <button
              class="tree-item dir"
              style="padding-left: {depth * 14 + 10}px"
              onclick={() => toggle(entry.path)}
              aria-label="Toggle {entry.name}"
            >
              <svg class="tree-chevron" class:open={expanded.has(entry.path)} width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>
              <svg class="tree-svg folder" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
              <span class="tree-name">{entry.name}</span>
              {#if $settings.fileColors[entry.path]}
                <span class="color-dot" style="background: {$settings.fileColors[entry.path]}"></span>
              {/if}
            </button>
            <div class="row-actions">
              <button type="button" title="New file" aria-label="New file in {entry.name}" onclick={(e) => { e.stopPropagation(); startCreate(entry.path, "file"); }}>+</button>
              <button type="button" title="Rename" aria-label="Rename {entry.name}" onclick={(e) => { e.stopPropagation(); startRename(entry); }}>✎</button>
              <button type="button" title="Move to Trash" aria-label="Delete {entry.name}" onclick={(e) => { e.stopPropagation(); ondeleteEntry?.({ path: entry.path, name: entry.name, isDir: true }); }}>×</button>
            </div>
          </div>
          {#if expanded.has(entry.path) && children.has(entry.path)}
            {@render treeList(children.get(entry.path) ?? [], depth + 1, entry.path)}
          {/if}
        {:else}
          <div
            class="tree-row"
            role="none"
            draggable={true}
            ondragstart={() => { dragSourcePath = entry.path; }}
            oncontextmenu={(e) => openContextMenu(e, entry)}
          >
            <button
              class="tree-item file"
              class:markdown={entry.is_markdown}
              class:textfile={entry.is_text || entry.name.toLowerCase().endsWith(".txt")}
              class:active={entry.path === activeFilePath}
              style="padding-left: {depth * 14 + 26}px"
              onclick={() => onopenFile?.({ path: entry.path })}
              aria-label="Open {entry.name}"
            >
              <svg class="tree-svg" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
              <span class="tree-name">{entry.name}</span>
              {#if entry.is_text || entry.name.toLowerCase().endsWith(".txt")}
                <span class="file-ext-badge" title="Plain Text (.txt)">TXT</span>
              {/if}
              {#if $settings.fileColors[entry.path]}
                <span class="color-dot" style="background: {$settings.fileColors[entry.path]}"></span>
              {/if}
            </button>
            <div class="row-actions">
              <button type="button" title="Rename" aria-label="Rename {entry.name}" onclick={(e) => { e.stopPropagation(); startRename(entry); }}>✎</button>
              <button type="button" title="Move to Trash" aria-label="Delete {entry.name}" onclick={(e) => { e.stopPropagation(); ondeleteEntry?.({ path: entry.path, name: entry.name, isDir: false }); }}>×</button>
            </div>
          </div>
        {/if}
      </li>
    {/each}
    {#if items.length > cap}
      <li>
        <button
          type="button"
          class="tree-item file"
          style="padding-left: {depth * 14 + 26}px; color: var(--color-accent);"
          onclick={() => expandDirCap(parentDir)}
        >
          Show {Math.min(DEFAULT_DIR_CAP, items.length - cap)} more ({items.length - cap} remaining)…
        </button>
      </li>
    {/if}
  </ul>
{/snippet}

<aside class="sidebar" style="width: {width}px" aria-label="File explorer">
  <div
    class="sidebar-header"
    class:drag-target={folderPath && dragOverDir === folderPath}
    role="none"
    ondragover={(e) => { if (folderPath) { e.preventDefault(); dragOverDir = folderPath; } }}
    ondragleave={() => { if (folderPath && dragOverDir === folderPath) dragOverDir = null; }}
    ondrop={async (e) => {
      if (!folderPath) return;
      e.preventDefault();
      dragOverDir = null;
      if (dragSourcePath) {
        await onmoveEntry?.({ sourcePath: dragSourcePath, targetDir: folderPath });
      }
      dragSourcePath = null;
    }}
  >
    <span class="sidebar-title" title={folderPath ?? "Explorer"}>
      {folderPath ? folderPath.split(/[\\/]/).pop() : "Explorer"}
    </span>
    <div class="header-actions">
      <button
        class="header-btn"
        title="Trash & Restore"
        aria-label="Open Trash"
        onclick={() => onopenTrash?.()}
      >
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6"/></svg>
      </button>
      {#if folderPath}
        <button
          class="header-btn"
          title="New file"
          aria-label="New file"
          onclick={() => folderPath && startCreate(folderPath, "file")}
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><line x1="12" y1="18" x2="12" y2="12"/><line x1="9" y1="15" x2="15" y2="15"/></svg>
        </button>
        <button
          class="header-btn"
          title="New folder"
          aria-label="New folder"
          onclick={() => folderPath && startCreate(folderPath, "folder")}
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/><line x1="12" y1="11" x2="12" y2="17"/><line x1="9" y1="14" x2="15" y2="14"/></svg>
        </button>
        <button
          class="header-btn"
          title="Refresh explorer"
          aria-label="Refresh explorer"
          onclick={async () => { await onrefresh?.(); await reloadExpandedDirs(); }}
        >
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 11-2.12-9.36L23 10"/></svg>
        </button>
      {/if}
      <button
        class="header-btn"
        title="Open folder"
        aria-label="Open folder"
        onclick={() => onopenFolder?.()}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
      </button>
    </div>
  </div>

  {#if $settings.savedWorkspaces.length > 0}
    <div class="ws-switcher">
      <select
        aria-label="Switch workspace"
        value={folderPath ?? ""}
        onchange={(e) => {
          const val = (e.target as HTMLSelectElement).value;
          if (val) onswitchWorkspace?.(val);
        }}
      >
        <option value="" disabled>Workspaces ({$settings.savedWorkspaces.length})…</option>
        {#each $settings.savedWorkspaces as ws (ws)}
          <option value={ws}>{ws.split(/[\\/]/).pop()} ({ws})</option>
        {/each}
      </select>
    </div>
  {/if}

  {#if visiblePinnedFiles.length > 0}
    <div class="pinned-section">
      <button
        type="button"
        class="section-toggle"
        onclick={() => { pinnedCollapsed = !pinnedCollapsed; }}
        aria-expanded={!pinnedCollapsed}
      >
        <span>{pinnedCollapsed ? "▸" : "▾"} Pinned ({visiblePinnedFiles.length})</span>
      </button>
      {#if !pinnedCollapsed}
        {#each visiblePinnedFiles as p (p)}
          <div class="tree-row pinned-row">
            <button
              type="button"
              class="tree-item file markdown"
              class:active={p === activeFilePath}
              onclick={() => onopenFile?.({ path: p })}
              title={p}
            >
              <svg class="tree-svg" width="12" height="12" viewBox="0 0 24 24" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
              <span class="tree-name">{p.split(/[\\/]/).pop()}</span>
            </button>
            <div class="row-actions">
              <button type="button" title="Unpin note" aria-label="Unpin {p.split(/[\\/]/).pop()}" onclick={() => togglePin(p)}>×</button>
            </div>
          </div>
        {/each}
      {/if}
    </div>
  {/if}

  {#if loading}
    <p class="sidebar-loading">Loading…</p>
  {:else if !folderPath}
    <div class="sidebar-empty">
      <svg class="empty-svg" width="44" height="44" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/>
        <path d="M9 14l2-2 2 2 3-3"/>
      </svg>
      <p>No folder open</p>
      <button class="primary-btn" onclick={() => onopenFolder?.()} aria-label="Open folder to see files">
        Open Folder
      </button>
      <button class="secondary-btn" onclick={() => onopenTemplates?.()} aria-label="Create note from template">
        New from Template…
      </button>

      {#if recentFiles.length > 0}
        <div class="recent-section">
          <h4>Recent Files</h4>
          <ul class="recent-list">
            {#each recentFiles.slice(0, 8) as fp (fp)}
              <li>
                <button
                  class="tree-item file markdown"
                  class:active={fp === activeFilePath}
                  onclick={() => onopenFile?.({ path: fp })}
                  title={fp}
                >
                  <svg class="tree-svg" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
                  <span class="tree-name">{fp.split(/[\\/]/).pop()}</span>
                </button>
              </li>
            {/each}
          </ul>
        </div>
      {/if}
    </div>
  {:else}
    {@render treeList(entries, 0, folderPath)}
  {/if}
</aside>

<ContextMenu
  visible={ctxMenu !== null}
  x={ctxMenu?.x ?? 0}
  y={ctxMenu?.y ?? 0}
  items={sidebarCtxItems}
  onclose={() => { ctxMenu = null; }}
>
  {#snippet footer()}
    {#if ctxMenu}
      <div class="ctx-colors">
        {#each LABEL_COLORS as col (col)}
          <button
            type="button"
            class="ctx-dot"
            style="background: {col}"
            title="Label color"
            aria-label="Label color"
            onclick={() => {
              if (!ctxMenu) return;
              setFileColor(ctxMenu.entry.path, col);
              ctxMenu = null;
            }}
          ></button>
        {/each}
        <button
          type="button"
          class="ctx-clear"
          title="Clear label"
          onclick={() => {
            if (!ctxMenu) return;
            setFileColor(ctxMenu.entry.path, null);
            ctxMenu = null;
          }}
        >×</button>
      </div>
    {/if}
  {/snippet}
</ContextMenu>

<style>
  .sidebar {
    width: 240px;
    min-width: 160px;
    max-width: 520px;
    display: flex;
    flex-direction: column;
    background: var(--color-sidebar-bg);
    border-right: none;
    overflow: hidden;
    flex-shrink: 0;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px 8px 12px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-sidebar-header);
    border-bottom: 1px solid var(--color-border);
    user-select: none;
    gap: 6px;
  }

  .sidebar-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .header-btn {
    background: none;
    border: none;
    cursor: pointer;
    padding: 4px;
    color: var(--color-sidebar-header);
    border-radius: 5px;
    display: inline-flex;
    align-items: center;
    transition: background 0.12s, color 0.12s;
  }

  .header-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .sidebar-loading,
  .sidebar-empty {
    padding: 18px 14px;
    font-size: 12.5px;
    color: var(--color-muted);
    text-align: center;
    overflow-y: auto;
  }

  .sidebar-empty p {
    margin: 0 0 10px;
  }

  .sidebar-empty .primary-btn {
    padding: 7px 14px;
    background: var(--color-accent);
    color: #fff;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 12.5px;
    font-weight: 500;
    transition: opacity 0.12s;
  }

  .sidebar-empty .primary-btn:hover {
    opacity: 0.9;
  }

  .sidebar-empty .secondary-btn {
    margin-top: 8px;
    padding: 7px 14px;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 6px;
    cursor: pointer;
    font-size: 12.5px;
    font-weight: 500;
    transition: background 0.12s, border-color 0.12s;
  }

  .sidebar-empty .secondary-btn:hover {
    background: var(--color-hover);
    border-color: var(--color-accent);
  }

  .recent-section {
    margin-top: 20px;
    text-align: left;
    border-top: 1px solid var(--color-border);
    padding-top: 12px;
  }

  .recent-section h4 {
    margin: 0 0 6px 0;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.07em;
    color: var(--color-sidebar-header);
  }

  .recent-list {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .file-tree {
    list-style: none;
    margin: 0;
    padding: 6px 4px;
    overflow-y: auto;
    flex: 1;
  }

  .file-tree.nested {
    padding: 0;
    overflow: visible;
  }

  .file-tree li {
    margin: 1px 0;
  }

  .tree-row {
    display: flex;
    align-items: center;
    position: relative;
    border-radius: 5px;
  }

  .tree-row.drag-target,
  .sidebar-header.drag-target {
    background: var(--color-accent-subtle);
    outline: 1px dashed var(--color-accent);
  }

  .ws-switcher {
    padding: 6px 8px;
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .ws-switcher select {
    width: 100%;
    padding: 3px 6px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    background: var(--color-input-bg);
    color: var(--color-text);
    font-size: 11.5px;
  }

  .pinned-section {
    padding: 6px 6px 4px;
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .section-toggle {
    display: flex;
    align-items: center;
    width: 100%;
    border: none;
    background: transparent;
    font-size: 10.5px;
    font-weight: 600;
    color: var(--color-muted);
    padding: 2px 6px 4px;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    cursor: pointer;
    text-align: left;
  }

  .section-toggle:hover {
    color: var(--color-text);
  }

  .empty-svg {
    color: var(--color-muted);
    opacity: 0.65;
    margin-bottom: 4px;
  }

  .color-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
    margin-left: auto;
  }

  .ctx-colors {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 6px 8px 4px;
    border-top: 1px solid var(--color-border);
    margin-top: 3px;
  }

  .ctx-dot {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: none;
    padding: 0;
    cursor: pointer;
  }

  .ctx-clear {
    background: transparent;
    border: none;
    padding: 0 4px;
    color: var(--color-muted);
    font-size: 12px;
    cursor: pointer;
  }

  .tree-row:hover {
    background: var(--color-sidebar-hover);
  }

  .tree-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: var(--ui-tree-py, 5px) 8px;
    background: none;
    border: none;
    border-radius: 5px;
    width: 100%;
    text-align: left;
    cursor: pointer;
    font-size: 12.5px;
    color: var(--color-sidebar-text);
    white-space: nowrap;
    overflow: hidden;
    flex: 1;
    min-width: 0;
    transition: color 0.1s;
  }

  .tree-row:hover .tree-item {
    color: var(--color-text);
  }

  .tree-item.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    font-weight: 500;
  }

  .row-actions {
    display: none;
    align-items: center;
    gap: 1px;
    padding-right: 4px;
    flex-shrink: 0;
  }

  .tree-row:hover .row-actions {
    display: flex;
  }

  .row-actions button {
    background: transparent;
    border: none;
    color: var(--color-muted);
    cursor: pointer;
    font-size: 11px;
    padding: 2px 4px;
    border-radius: 4px;
    line-height: 1;
  }

  .row-actions button:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .inline-edit-row {
    padding: 2px 6px;
  }

  .inline-edit-row input {
    width: 100%;
    padding: 3px 6px;
    font-size: 12.5px;
    background: var(--color-bg);
    color: var(--color-text);
    border: 1px solid var(--color-accent);
    border-radius: 4px;
    outline: none;
  }

  .tree-name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tree-chevron {
    flex-shrink: 0;
    color: var(--color-muted);
    transition: transform 0.12s ease;
  }

  .tree-chevron.open {
    transform: rotate(90deg);
  }

  .tree-svg {
    flex-shrink: 0;
    color: var(--color-muted);
  }

  .tree-item.markdown .tree-svg,
  .tree-item.active .tree-svg {
    color: var(--color-accent);
  }

  .tree-item.textfile .tree-svg {
    color: var(--color-text-secondary);
  }

  .file-ext-badge {
    margin-left: auto;
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.04em;
    padding: 1px 4px;
    border-radius: 3px;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    color: var(--color-muted);
    flex-shrink: 0;
  }
</style>
