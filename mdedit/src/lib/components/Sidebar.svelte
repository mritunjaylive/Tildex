<script lang="ts">
  import { workspace, type DirEntry } from "../stores/workspace";

  interface Props {
    folderPath?: string | null;
    entries?: DirEntry[];
    loading?: boolean;
    activeFilePath?: string | null;
    recentFiles?: string[];
    onopenFile?: (detail: { path: string }) => void;
    onopenFolder?: () => void;
  }

  let {
    folderPath = null,
    entries = [],
    loading = false,
    activeFilePath = null,
    recentFiles = [],
    onopenFile,
    onopenFolder,
  }: Props = $props();

  let expanded = $state(new Set<string>());
  let children = $state(new Map<string, DirEntry[]>());

  $effect(() => {
    const _fp = folderPath;
    expanded = new Set();
    children = new Map();
  });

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
</script>

{#snippet treeList(items: DirEntry[], depth: number)}
  <ul class="file-tree" class:nested={depth > 0} role={depth === 0 ? "tree" : "group"} aria-label={depth === 0 ? "File tree" : undefined}>
    {#each items as entry (entry.path)}
      <li
        role="treeitem"
        aria-selected={!entry.is_dir && entry.path === activeFilePath}
        aria-expanded={entry.is_dir ? expanded.has(entry.path) : undefined}
      >
        {#if entry.is_dir}
          <button
            class="tree-item dir"
            style="padding-left: {depth * 14 + 10}px"
            onclick={() => toggle(entry.path)}
            aria-label="Toggle {entry.name}"
          >
            <svg class="tree-chevron" class:open={expanded.has(entry.path)} width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>
            <svg class="tree-svg folder" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
            <span class="tree-name">{entry.name}</span>
          </button>
          {#if expanded.has(entry.path) && children.has(entry.path)}
            {@render treeList(children.get(entry.path) ?? [], depth + 1)}
          {/if}
        {:else}
          <button
            class="tree-item file"
            class:markdown={entry.is_markdown}
            class:active={entry.path === activeFilePath}
            style="padding-left: {depth * 14 + 26}px"
            onclick={() => onopenFile?.({ path: entry.path })}
            aria-label="Open {entry.name}"
          >
            <svg class="tree-svg" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 00-2 2v16a2 2 0 002 2h12a2 2 0 002-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>
            <span class="tree-name">{entry.name}</span>
          </button>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<aside class="sidebar" aria-label="File explorer">
  <div class="sidebar-header">
    <span class="sidebar-title" title={folderPath ?? "Explorer"}>
      {folderPath ? folderPath.split(/[\\/]/).pop() : "Explorer"}
    </span>
    <button
      class="open-folder-btn"
      title="Open folder"
      aria-label="Open folder"
      onclick={() => onopenFolder?.()}
    >
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 01-2 2H4a2 2 0 01-2-2V5a2 2 0 012-2h5l2 3h9a2 2 0 012 2z"/></svg>
    </button>
  </div>

  {#if loading}
    <p class="sidebar-loading">Loading…</p>
  {:else if !folderPath}
    <div class="sidebar-empty">
      <p>No folder open</p>
      <button class="primary-btn" onclick={() => onopenFolder?.()} aria-label="Open folder to see files">
        Open Folder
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
    {@render treeList(entries, 0)}
  {/if}
</aside>

<style>
  .sidebar {
    width: 232px;
    min-width: 170px;
    max-width: 400px;
    display: flex;
    flex-direction: column;
    background: var(--color-sidebar-bg);
    border-right: 1px solid var(--color-border);
    overflow: hidden;
    flex-shrink: 0;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-sidebar-header);
    border-bottom: 1px solid var(--color-border);
    user-select: none;
  }

  .sidebar-title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .open-folder-btn {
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

  .open-folder-btn:hover {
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
    transition: background 0.12s;
  }

  .sidebar-empty .primary-btn:hover {
    background: var(--color-accent-hover);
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

  .tree-item {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: var(--ui-tree-py, 5px) 10px;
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
    transition: background 0.1s, color 0.1s;
  }

  .tree-item:hover {
    background: var(--color-sidebar-hover);
    color: var(--color-text);
  }

  .tree-item.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    font-weight: 500;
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
</style>
