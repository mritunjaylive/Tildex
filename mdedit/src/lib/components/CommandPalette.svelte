<script lang="ts">
  import { fade, fly } from "svelte/transition";

  export interface Command {
    id: string;
    label: string;
    shortcut?: string;
    action: () => void;
  }

  interface Props {
    visible?: boolean;
    commands?: Command[];
    onclose?: () => void;
  }

  let { visible = false, commands = [], onclose }: Props = $props();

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
      ? commands
      : commands.filter(c => c.label.toLowerCase().includes(query.toLowerCase()))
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
      const cmd = filtered[selectedIdx];
      if (cmd) { cmd.action(); onclose?.(); }
    }
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="palette-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="palette" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Command palette">
    <div class="palette-input-row">
      <span class="palette-gt">&gt;</span>
      <input
        bind:this={inputEl}
        bind:value={query}
        type="text"
        placeholder="Type a command…"
        aria-label="Command search"
        onkeydown={handleKeydown}
      />
    </div>
    <ul role="listbox">
      {#each filtered as cmd, i (cmd.id)}
        <li
          role="option"
          tabindex="-1"
          aria-selected={i === selectedIdx}
          class:selected={i === selectedIdx}
          onclick={() => { cmd.action(); onclose?.(); }}
          onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { cmd.action(); onclose?.(); } }}
        >
          <span class="cmd-label">{cmd.label}</span>
          {#if cmd.shortcut}
            <kbd>{cmd.shortcut}</kbd>
          {/if}
        </li>
      {/each}
      {#if filtered.length === 0}
        <li class="no-results">No commands found</li>
      {/if}
    </ul>
  </div>
{/if}

<style>
  .palette-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(3px);
    z-index: 300;
  }

  .palette {
    position: fixed;
    top: 64px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 301;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 10px;
    width: 540px;
    max-width: 94vw;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.35);
    overflow: hidden;
  }

  .palette-input-row {
    display: flex;
    align-items: center;
    padding: 0 14px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-bg);
  }

  .palette-gt {
    font-size: 14px;
    font-family: var(--font-mono);
    color: var(--color-accent);
    margin-right: 8px;
    font-weight: 700;
  }

  input {
    flex: 1;
    padding: 13px 0;
    border: none;
    font-size: 14px;
    background: transparent;
    color: var(--color-text);
    outline: none;
  }

  input::placeholder {
    color: var(--color-muted);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 6px;
    max-height: 380px;
    overflow-y: auto;
  }

  li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 12px;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    color: var(--color-text-secondary);
    gap: 12px;
  }

  li:hover, li.selected {
    background: var(--color-accent-subtle);
    color: var(--color-text);
  }

  .cmd-label { flex: 1; }

  kbd {
    font-family: var(--font-mono);
    font-size: 11px;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 4px;
    padding: 2px 6px;
    color: var(--color-muted);
    white-space: nowrap;
  }

  .no-results {
    color: var(--color-muted);
    text-align: center;
    padding: 16px;
    cursor: default;
  }
  .no-results:hover { background: transparent; color: var(--color-muted); }
</style>
