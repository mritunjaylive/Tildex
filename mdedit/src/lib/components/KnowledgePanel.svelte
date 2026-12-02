<script lang="ts">
  import { workspaceIndex, findBacklinks, collectTagGroups } from "../stores/workspaceIndex";

  interface Props {
    activeFilePath?: string | null;
    activeTitle?: string;
    activeContent?: string;
    onopenFile?: (detail: { path: string; line?: number }) => void;
    onopenWikiLink?: (target: string) => void;
    onrefreshIndex?: () => void;
  }

  let {
    activeFilePath = null,
    activeTitle = "Untitled",
    activeContent = "",
    onopenFile,
    onopenWikiLink,
    onrefreshIndex,
  }: Props = $props();

  let activeSection: "links" | "tags" = $state("links");
  let selectedTag: string | null = $state(null);

  const backlinks = $derived(findBacklinks($workspaceIndex.notes, activeFilePath, activeTitle));
  const tagGroups = $derived(collectTagGroups($workspaceIndex.notes));

  const outgoingLinks = $derived.by(() => {
    const matches = new Set<string>();
    const re = /\[\[([^\[\]\n|]+)(?:\|[^\[\]\n]+)?\]\]/g;
    let m: RegExpExecArray | null;
    while ((m = re.exec(activeContent)) !== null) {
      const target = m[1].trim();
      if (target && target.toLowerCase() !== "toc") matches.add(target);
    }
    return Array.from(matches);
  });
</script>

<aside class="knowledge-panel" aria-label="Backlinks and Tags">
  <div class="kp-header">
    <div class="kp-tabs" role="tablist">
      <button
        type="button"
        role="tab"
        aria-selected={activeSection === "links"}
        class:active={activeSection === "links"}
        onclick={() => { activeSection = "links"; }}
      >
        Links ({backlinks.length})
      </button>
      <button
        type="button"
        role="tab"
        aria-selected={activeSection === "tags"}
        class:active={activeSection === "tags"}
        onclick={() => { activeSection = "tags"; }}
      >
        Tags ({tagGroups.length})
      </button>
    </div>
    <button
      type="button"
      class="refresh-btn"
      title="Re-index workspace"
      aria-label="Re-index workspace"
      onclick={() => onrefreshIndex?.()}
    >
      ↻
    </button>
  </div>

  <div class="kp-body">
    {#if $workspaceIndex.loading}
      <p class="kp-muted">Indexing workspace…</p>
    {:else if activeSection === "links"}
      <div class="kp-group">
        <h4>Backlinks ({backlinks.length})</h4>
        {#if backlinks.length === 0}
          <p class="kp-muted">No other notes link to this note yet via <code>[[wiki-links]]</code>.</p>
        {:else}
          <ul class="kp-list">
            {#each backlinks as bl, idx (`${bl.source.path}:${bl.line_number}:${idx}`)}
              <li>
                <button
                  type="button"
                  class="kp-item"
                  onclick={() => onopenFile?.({ path: bl.source.path, line: bl.line_number })}
                >
                  <span class="kp-item-title">{bl.source.name}</span>
                  <span class="kp-item-sub">L{bl.line_number + 1}: {bl.line_text}</span>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>

      <div class="kp-group">
        <h4>Outgoing Wiki-Links ({outgoingLinks.length})</h4>
        {#if outgoingLinks.length === 0}
          <p class="kp-muted">Use <code>[[Note Name]]</code> to link notes.</p>
        {:else}
          <ul class="kp-list">
            {#each outgoingLinks as target (target)}
              <li>
                <button
                  type="button"
                  class="kp-item"
                  onclick={() => onopenWikiLink?.(target)}
                >
                  <span class="kp-item-title">[[{target}]]</span>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else}
      <div class="kp-group">
        <h4>Workspace Tags ({tagGroups.length})</h4>
        {#if tagGroups.length === 0}
          <p class="kp-muted">Add <code>#tags</code> or YAML <code>tags:</code> to organize notes.</p>
        {:else}
          <div class="tag-cloud">
            {#each tagGroups as grp (grp.tag)}
              <button
                type="button"
                class="tag-pill"
                class:active={selectedTag === grp.tag}
                onclick={() => { selectedTag = selectedTag === grp.tag ? null : grp.tag; }}
              >
                #{grp.tag} <span>{grp.notes.length}</span>
              </button>
            {/each}
          </div>

          {#if selectedTag}
            {@const group = tagGroups.find((g) => g.tag === selectedTag)}
            {#if group}
              <h4 class="matching-title">Notes with #{selectedTag}</h4>
              <ul class="kp-list">
                {#each group.notes as n (n.path)}
                  <li>
                    <button
                      type="button"
                      class="kp-item"
                      onclick={() => onopenFile?.({ path: n.path })}
                    >
                      <span class="kp-item-title">{n.name}</span>
                      <span class="kp-item-sub">{n.relative_path}</span>
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          {/if}
        {/if}
      </div>
    {/if}
  </div>
</aside>

<style>
  .knowledge-panel {
    width: 260px;
    min-width: 220px;
    border-left: 1px solid var(--color-border);
    background: var(--color-sidebar-bg);
    color: var(--color-text);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    flex-shrink: 0;
  }

  .kp-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-bottom: 1px solid var(--color-border);
  }

  .kp-tabs {
    display: flex;
    gap: 4px;
  }

  .kp-tabs button {
    padding: 4px 8px;
    border: none;
    border-radius: 5px;
    background: transparent;
    color: var(--color-muted);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .kp-tabs button.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }

  .refresh-btn {
    border: none;
    background: transparent;
    color: var(--color-muted);
    cursor: pointer;
    font-size: 14px;
    padding: 2px 6px;
    border-radius: 4px;
  }

  .refresh-btn:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .kp-body {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .kp-group h4 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-muted);
  }

  .matching-title {
    margin-top: 14px !important;
  }

  .kp-muted {
    margin: 0;
    font-size: 12px;
    color: var(--color-muted);
    line-height: 1.45;
  }

  .kp-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .kp-item {
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px 8px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    color: var(--color-text);
    text-align: left;
    cursor: pointer;
  }

  .kp-item:hover {
    background: var(--color-sidebar-hover);
    border-color: var(--color-border);
  }

  .kp-item-title {
    font-size: 12.5px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .kp-item-sub {
    font-size: 11px;
    color: var(--color-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .tag-cloud {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tag-pill {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 3px 8px;
    border-radius: 999px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 11.5px;
    cursor: pointer;
  }

  .tag-pill span {
    color: var(--color-muted);
    font-size: 10.5px;
  }

  .tag-pill:hover,
  .tag-pill.active {
    border-color: var(--color-accent);
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }
</style>
