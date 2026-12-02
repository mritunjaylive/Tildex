<script lang="ts">
  import { fly } from "svelte/transition";

  export interface FindOptions {
    query: string;
    caseSensitive: boolean;
    useRegex: boolean;
    wholeWord: boolean;
  }

  export interface ReplacePreviewItem {
    line: number;
    before: string;
    after: string;
  }

  interface Props {
    visible?: boolean;
    matchInfo?: { current: number; total: number };
    onclose?: () => void;
    onqueryChange?: (detail: FindOptions) => void;
    onfind?: (detail: FindOptions & { direction: "next" | "prev" }) => void;
    onreplace?: (detail: FindOptions & { replacement: string }) => void;
    onreplaceAll?: (detail: FindOptions & { replacement: string }) => void;
    onpreviewReplace?: (detail: FindOptions & { replacement: string }) => ReplacePreviewItem[];
  }

  let {
    visible = false,
    matchInfo = { current: 0, total: 0 },
    onclose,
    onqueryChange,
    onfind,
    onreplace,
    onreplaceAll,
    onpreviewReplace,
  }: Props = $props();

  let query = $state("");
  let replacement = $state("");
  let caseSensitive = $state(false);
  let useRegex = $state(false);
  let wholeWord = $state(false);
  let showReplace = $state(false);
  let showPreview = $state(false);
  let previewItems = $state<ReplacePreviewItem[]>([]);
  let queryInput: HTMLInputElement | undefined = $state();

  $effect(() => {
    if (visible && queryInput) {
      queryInput.focus();
      queryInput.select();
    }
  });

  function emitQueryChange() {
    onqueryChange?.({ query, caseSensitive, useRegex, wholeWord });
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { onclose?.(); return; }
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      onfind?.({ query, caseSensitive, useRegex, wholeWord, direction: "next" });
    }
    if (e.key === "Enter" && e.shiftKey) {
      e.preventDefault();
      onfind?.({ query, caseSensitive, useRegex, wholeWord, direction: "prev" });
    }
  }
</script>

{#if visible}
  <div class="find-replace" transition:fly={{ y: -10, duration: 120 }} role="dialog" aria-label="Find and replace">
    <div class="find-row">
      <input
        bind:this={queryInput}
        bind:value={query}
        type="text"
        placeholder="Find…"
        aria-label="Find"
        oninput={emitQueryChange}
        onkeydown={handleKeydown}
        class:invalid={useRegex && (() => { try { new RegExp(query); return false; } catch { return true; } })()}
      />
      {#if query.length > 0}
        <span class="match-count" class:empty={matchInfo.total === 0}>
          {matchInfo.total === 0 ? "0/0" : `${matchInfo.current}/${matchInfo.total}`}
        </span>
      {/if}
      <button onclick={() => onfind?.({ query, caseSensitive, useRegex, wholeWord, direction: "prev" })} title="Previous (Shift+Enter)" aria-label="Previous match">▲</button>
      <button onclick={() => onfind?.({ query, caseSensitive, useRegex, wholeWord, direction: "next" })} title="Next (Enter)" aria-label="Next match">▼</button>
      <button
        class:active={caseSensitive}
        onclick={() => { caseSensitive = !caseSensitive; emitQueryChange(); }}
        title="Case sensitive"
        aria-label="Toggle case sensitive"
        aria-pressed={caseSensitive}
      >Aa</button>
      <button
        class:active={wholeWord}
        onclick={() => { wholeWord = !wholeWord; emitQueryChange(); }}
        title="Whole word"
        aria-label="Toggle whole word"
        aria-pressed={wholeWord}
      >Ab|</button>
      <button
        class:active={useRegex}
        onclick={() => { useRegex = !useRegex; emitQueryChange(); }}
        title="Use regex"
        aria-label="Toggle regex"
        aria-pressed={useRegex}
      >.*</button>
      <button onclick={() => showReplace = !showReplace} title="Toggle replace" aria-label="Toggle replace panel" aria-expanded={showReplace}>⇄</button>
      <button onclick={onclose} title="Close (Escape)" aria-label="Close find/replace">✕</button>
    </div>

    {#if showReplace}
      <div class="replace-row">
        <input
          bind:value={replacement}
          type="text"
          placeholder="Replace with…"
          aria-label="Replace with"
          onkeydown={(e) => { if (e.key === "Enter") onreplace?.({ query, replacement, caseSensitive, useRegex, wholeWord }); }}
        />
        <button onclick={() => onreplace?.({ query, replacement, caseSensitive, useRegex, wholeWord })} aria-label="Replace next">Replace</button>
        <button onclick={() => { onreplaceAll?.({ query, replacement, caseSensitive, useRegex, wholeWord }); showPreview = false; }} aria-label="Replace all">Replace All</button>
        {#if onpreviewReplace}
          <button
            class:active={showPreview}
            onclick={() => {
              showPreview = !showPreview;
              if (showPreview) {
                previewItems = onpreviewReplace({ query, replacement, caseSensitive, useRegex, wholeWord });
              }
            }}
            title="Preview all replacements"
          >Preview</button>
        {/if}
      </div>
      {#if showPreview}
        <div class="replace-preview">
          {#if previewItems.length === 0}
            <div class="rp-empty">No matches to replace</div>
          {:else}
            {#each previewItems as item (item.line + item.before)}
              <div class="rp-row">
                <span class="rp-ln">L{item.line}</span>
                <span class="rp-before">{item.before}</span>
                <span class="rp-arrow">→</span>
                <span class="rp-after">{item.after}</span>
              </div>
            {/each}
          {/if}
        </div>
      {/if}
    {/if}
  </div>
{/if}

<style>
  .find-replace {
    position: absolute;
    top: 8px;
    right: 12px;
    z-index: 100;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 8px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
    min-width: 370px;
  }

  .find-row, .replace-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  input {
    flex: 1;
    min-width: 110px;
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    font-size: 13px;
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
  }

  input::placeholder {
    color: var(--color-muted);
  }

  .replace-preview {
    max-height: 160px;
    overflow-y: auto;
    border-top: 1px solid var(--color-border);
    padding-top: 6px;
    font-family: var(--font-mono);
    font-size: 11px;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .rp-empty { color: var(--color-muted); padding: 4px; }
  .rp-row { display: flex; gap: 6px; align-items: baseline; white-space: nowrap; overflow: hidden; }
  .rp-ln { color: var(--color-muted); width: 32px; flex-shrink: 0; }
  .rp-before { color: var(--color-danger); text-decoration: line-through; overflow: hidden; text-overflow: ellipsis; max-width: 150px; }
  .rp-arrow { color: var(--color-muted); }
  .rp-after { color: var(--color-success); overflow: hidden; text-overflow: ellipsis; max-width: 150px; }

  input:focus {
    border-color: var(--color-accent);
  }

  input.invalid {
    border-color: var(--color-danger);
    background: var(--color-danger-bg);
  }

  .match-count {
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    color: var(--color-text-secondary);
    padding: 0 4px;
    white-space: nowrap;
  }

  .match-count.empty {
    color: var(--color-danger);
  }

  button {
    padding: 4px 7px;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 4px;
    cursor: pointer;
    font-size: 12px;
    color: var(--color-text-secondary);
    white-space: nowrap;
  }

  button:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  button.active {
    background: var(--color-toolbar-active);
    color: var(--color-accent);
    border-color: var(--color-accent);
  }
</style>
