<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface SearchResult {
    file: string;
    line_number: number;
    line_text: string;
  }

  interface Props {
    visible?: boolean;
    folderPath?: string | null;
    width?: number;
    onopen?: (detail: { path: string; line: number }) => void;
    onclose?: () => void;
  }

  let { visible = false, folderPath = null, width = 260, onopen, onclose }: Props = $props();

  let query = $state("");
  let caseSensitive = $state(false);
  let useRegex = $state(false);
  let results: SearchResult[] = $state([]);
  let searching = $state(false);
  let error = $state("");
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  let inputEl: HTMLInputElement | undefined = $state();
  let visibleHitLimit = $state(120);

  $effect(() => {
    if (visible) setTimeout(() => inputEl?.focus(), 0);
  });

  function scheduleSearch() {
    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(runSearch, 300);
  }

  async function runSearch() {
    if (!query.trim() || !folderPath) {
      results = [];
      return;
    }
    searching = true;
    error = "";
    visibleHitLimit = 120;
    try {
      results = await invoke<SearchResult[]>("find_in_folder", {
        folder: folderPath,
        query,
        caseSensitive,
        useRegex,
      });
    } catch (e) {
      error = String(e);
      results = [];
    } finally {
      searching = false;
    }
  }

  // Cap visible hits for responsive DOM on large workspaces
  const cappedResults = $derived(results.slice(0, visibleHitLimit));

  // Group capped results by file
  const grouped = $derived(
    cappedResults.reduce<Record<string, SearchResult[]>>((acc, r) => {
      (acc[r.file] ??= []).push(r);
      return acc;
    }, {})
  );

  function shortPath(full: string): string {
    if (!folderPath) return full;
    return full.startsWith(folderPath) ? full.slice(folderPath.length).replace(/^[\\/]/, "") : full;
  }
</script>

{#if visible}
  <div class="find-folder" style="width: {width}px" aria-label="Find in folder">
    <div class="header">
      <span class="title">Search in folder</span>
      <button onclick={onclose} aria-label="Close">✕</button>
    </div>

    <div class="search-row">
      <input
        bind:this={inputEl}
        bind:value={query}
        type="text"
        placeholder="Search…"
        aria-label="Search query"
        oninput={scheduleSearch}
        onkeydown={(e) => { if (e.key === "Escape") onclose?.(); if (e.key === "Enter") runSearch(); }}
      />
      <button
        class:active={caseSensitive}
        onclick={() => { caseSensitive = !caseSensitive; scheduleSearch(); }}
        title="Case sensitive"
        aria-pressed={caseSensitive}
      >Aa</button>
      <button
        class:active={useRegex}
        onclick={() => { useRegex = !useRegex; scheduleSearch(); }}
        title="Regex"
        aria-pressed={useRegex}
      >.*</button>
    </div>

    {#if !folderPath}
      <p class="info">Open a folder to search.</p>
    {:else if searching}
      <p class="info">Searching…</p>
    {:else if error}
      <p class="error">{error}</p>
    {:else if query && results.length === 0}
      <p class="info">No results.</p>
    {:else}
      <div class="results-count">
        {#if results.length > 0}
          {results.length} result{results.length !== 1 ? "s" : ""}
          in {Object.keys(grouped).length} file{Object.keys(grouped).length !== 1 ? "s" : ""}
        {/if}
      </div>
      <ul class="results">
        {#each Object.entries(grouped) as [file, hits] (file)}
          <li class="file-group">
            <div class="file-name" title={file}>{shortPath(file)}</div>
            <ul class="hits">
              {#each hits as hit (`${hit.line_number}-${hit.line_text}`)}
                <li>
                  <button
                    class="hit"
                    onclick={() => onopen?.({ path: file, line: hit.line_number - 1 })}
                    title="Go to line {hit.line_number}"
                  >
                    <span class="line-num">{hit.line_number}</span>
                    <span class="line-text">{hit.line_text}</span>
                  </button>
                </li>
              {/each}
            </ul>
          </li>
        {/each}
        {#if results.length > visibleHitLimit}
          <li class="file-group">
            <button
              type="button"
              class="hit"
              onclick={() => { visibleHitLimit += 120; }}
            >
              Show 120 more ({results.length - visibleHitLimit} remaining)…
            </button>
          </li>
        {/if}
      </ul>
    {/if}
  </div>
{/if}

<style>
  .find-folder {
    display: flex;
    flex-direction: column;
    background: var(--color-sidebar-bg, #f7f7f7);
    border-right: none;
    width: 260px;
    min-width: 160px;
    max-width: 520px;
    overflow: hidden;
    flex-shrink: 0;
    font-size: 13px;
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    font-size: 12px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-sidebar-header, #555);
    border-bottom: 1px solid var(--color-border, #ddd);
    user-select: none;
  }

  .header button {
    background: none; border: none; cursor: pointer; padding: 2px 4px;
    color: var(--color-sidebar-header, #555);
  }

  .search-row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 6px 8px;
    border-bottom: 1px solid var(--color-border, #ddd);
  }

  input {
    flex: 1;
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    font-size: 13px;
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
  }

  input::placeholder { color: var(--color-muted); }
  input:focus { border-color: var(--color-accent); }

  button {
    padding: 4px 7px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    cursor: pointer;
    font-size: 11px;
    color: var(--color-text-secondary);
  }
  button:hover { background: var(--color-toolbar-hover); color: var(--color-text); }
  button.active { background: var(--color-toolbar-active); color: var(--color-accent); border-color: var(--color-accent); }

  .info, .error { padding: 12px; color: var(--color-muted); font-size: 12px; }
  .error { color: var(--color-danger); }

  .results-count {
    padding: 4px 10px;
    font-size: 11px;
    color: var(--color-muted, #888);
    border-bottom: 1px solid var(--color-border, #ddd);
  }

  .results {
    list-style: none; margin: 0; padding: 0;
    overflow-y: auto; flex: 1;
  }

  .file-group { border-bottom: 1px solid var(--color-border, #eee); }

  .file-name {
    padding: 5px 10px 3px;
    font-size: 11px;
    font-weight: 600;
    color: var(--color-accent, #0078d4);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .hits { list-style: none; margin: 0; padding: 0; }

  .hit {
    display: flex;
    align-items: baseline;
    gap: 8px;
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    cursor: pointer;
    padding: 2px 10px 2px 20px;
    font-size: 12px;
    color: var(--color-sidebar-text, #333);
  }

  .hit:hover { background: var(--color-sidebar-hover, #e8e8e8); }

  .line-num {
    color: var(--color-muted, #999);
    min-width: 28px;
    text-align: right;
    flex-shrink: 0;
    font-variant-numeric: tabular-nums;
  }

  .line-text {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex: 1;
  }
</style>
