<script lang="ts">
  import { fade, fly } from "svelte/transition";

  interface FileEntry {
    name: string;
    path: string;
    relativePath: string;
  }

  interface Props {
    visible?: boolean;
    files?: FileEntry[];
    onselect?: (detail: { path: string }) => void;
    onclose?: () => void;
  }

  let {
    visible = false,
    files = [],
    onselect,
    onclose,
  }: Props = $props();

  let query = $state("");
  let selectedIdx = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();

  $effect(() => {
    if (visible) {
      query = "";
      selectedIdx = 0;
      setTimeout(() => inputEl?.focus(), 0);
    }
  });

  const filtered = $derived(
    query.trim() === ""
      ? files.slice(0, 50)
      : files
          .filter(f => f.relativePath.toLowerCase().includes(query.toLowerCase()))
          .slice(0, 50)
  );

  $effect(() => {
    const _len = filtered.length;
    selectedIdx = 0;
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { onclose?.(); return; }
    if (e.key === "ArrowDown") { e.preventDefault(); selectedIdx = Math.min(selectedIdx + 1, Math.max(0, filtered.length - 1)); return; }
    if (e.key === "ArrowUp") { e.preventDefault(); selectedIdx = Math.max(selectedIdx - 1, 0); return; }
    if (e.key === "Enter") {
      const item = filtered[selectedIdx];
      if (item) onselect?.({ path: item.path });
    }
  }

  function escapeHtml(s: string): string {
    return s
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function highlight(text: string, q: string): string {
    if (!q.trim()) return escapeHtml(text);
    const idx = text.toLowerCase().indexOf(q.toLowerCase());
    if (idx < 0) return escapeHtml(text);
    return (
      escapeHtml(text.slice(0, idx)) +
      `<mark>${escapeHtml(text.slice(idx, idx + q.length))}</mark>` +
      escapeHtml(text.slice(idx + q.length))
    );
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="quick-open-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="quick-open" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Quick open file">
    <input
      bind:this={inputEl}
      bind:value={query}
      type="text"
      placeholder="Type to search files…"
      aria-label="File search"
      onkeydown={handleKeydown}
    />
    <ul role="listbox" aria-label="Files">
      {#each filtered as file, i (file.path)}
        <li
          role="option"
          aria-selected={i === selectedIdx}
          class:selected={i === selectedIdx}
          onclick={() => onselect?.({ path: file.path })}
        >
          <span class="file-name">{@html highlight(file.name, query)}</span>
          <span class="file-path">{@html highlight(file.relativePath, query)}</span>
        </li>
      {/each}
      {#if filtered.length === 0}
        <li class="no-results">No files found</li>
      {/if}
    </ul>
  </div>
{/if}

<style>
  .quick-open-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(3px);
    z-index: 200;
  }

  .quick-open {
    position: fixed;
    top: 64px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 201;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 10px;
    width: 520px;
    max-width: 94vw;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.35);
    overflow: hidden;
  }

  input {
    width: 100%;
    padding: 13px 16px;
    border: none;
    border-bottom: 1px solid var(--color-border);
    font-size: 14px;
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
    box-sizing: border-box;
  }

  input::placeholder {
    color: var(--color-muted);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 6px;
    max-height: 360px;
    overflow-y: auto;
  }

  li {
    padding: 8px 12px;
    border-radius: 6px;
    cursor: pointer;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  li:hover, li.selected {
    background: var(--color-accent-subtle);
  }

  .file-name {
    font-size: 13px;
    font-weight: 500;
    color: var(--color-text);
  }

  .file-path {
    font-size: 11px;
    color: var(--color-muted);
  }

  li :global(mark) {
    background: var(--color-mark-bg);
    color: var(--color-mark-text);
    border-radius: 2px;
    padding: 0 2px;
  }

  .no-results {
    color: var(--color-muted);
    font-size: 13px;
    text-align: center;
    padding: 16px;
    cursor: default;
  }

  .no-results:hover {
    background: transparent;
  }
</style>
