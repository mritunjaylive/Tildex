<script lang="ts">
  import { fly } from "svelte/transition";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
    onfind?: (detail: { query: string; caseSensitive: boolean; useRegex: boolean; direction: "next" | "prev" }) => void;
    onreplace?: (detail: { query: string; replacement: string; caseSensitive: boolean; useRegex: boolean }) => void;
    onreplaceAll?: (detail: { query: string; replacement: string; caseSensitive: boolean; useRegex: boolean }) => void;
  }

  let {
    visible = false,
    onclose,
    onfind,
    onreplace,
    onreplaceAll,
  }: Props = $props();

  let query = $state("");
  let replacement = $state("");
  let caseSensitive = $state(false);
  let useRegex = $state(false);
  let showReplace = $state(false);
  let queryInput: HTMLInputElement | undefined = $state();

  $effect(() => {
    if (visible && queryInput) queryInput.focus();
  });

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") { onclose?.(); }
    if (e.key === "Enter" && !e.shiftKey) { onfind?.({ query, caseSensitive, useRegex, direction: "next" }); }
    if (e.key === "Enter" && e.shiftKey) { onfind?.({ query, caseSensitive, useRegex, direction: "prev" }); }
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
        onkeydown={handleKeydown}
        class:invalid={useRegex && (() => { try { new RegExp(query); return false; } catch { return true; } })()}
      />
      <button onclick={() => onfind?.({ query, caseSensitive, useRegex, direction: "prev" })} title="Previous (Shift+Enter)" aria-label="Previous match">▲</button>
      <button onclick={() => onfind?.({ query, caseSensitive, useRegex, direction: "next" })} title="Next (Enter)" aria-label="Next match">▼</button>
      <button
        class:active={caseSensitive}
        onclick={() => caseSensitive = !caseSensitive}
        title="Case sensitive"
        aria-label="Toggle case sensitive"
        aria-pressed={caseSensitive}
      >Aa</button>
      <button
        class:active={useRegex}
        onclick={() => useRegex = !useRegex}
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
          onkeydown={(e) => { if (e.key === "Enter") onreplace?.({ query, replacement, caseSensitive, useRegex }); }}
        />
        <button onclick={() => onreplace?.({ query, replacement, caseSensitive, useRegex })} aria-label="Replace next">Replace</button>
        <button onclick={() => onreplaceAll?.({ query, replacement, caseSensitive, useRegex })} aria-label="Replace all">Replace All</button>
      </div>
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
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.22);
    min-width: 330px;
  }

  .find-row, .replace-row {
    display: flex;
    align-items: center;
    gap: 4px;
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

  input::placeholder {
    color: var(--color-muted);
  }

  input:focus {
    border-color: var(--color-accent);
  }

  input.invalid {
    border-color: var(--color-danger);
    background: var(--color-danger-bg);
  }

  button {
    padding: 4px 8px;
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
