<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { settings } from "../stores/settings";

  interface ShortcutRow {
    action: string;
    keys: string;
    note?: string;
  }

  interface ShortcutGroup {
    category: string;
    items: ShortcutRow[];
  }

  interface Props {
    visible?: boolean;
    onclose?: () => void;
  }

  let { visible = false, onclose }: Props = $props();
  let query = $state("");
  let searchEl: HTMLInputElement | undefined = $state();

  $effect(() => {
    if (visible) {
      query = "";
      setTimeout(() => searchEl?.focus(), 0);
    }
  });

  function k(name: string, fallback: string): string {
    return $settings.customShortcuts[name]?.trim() || fallback;
  }

  const groups = $derived.by((): ShortcutGroup[] => {
    const base: ShortcutGroup[] = [
      {
        category: "File & Tabs",
        items: [
          { action: "New Note / Tab", keys: k("newTab", "Ctrl+T") },
          { action: "Open File", keys: "Ctrl+O" },
          { action: "Quick Open Workspace File", keys: k("quickOpen", "Ctrl+P") },
          { action: "Save", keys: k("save", "Ctrl+S") },
          { action: "Save As", keys: "Ctrl+Shift+S" },
          { action: "Close Active Tab", keys: "Ctrl+W" },
        ],
      },
      {
        category: "Editing & Formatting",
        items: [
          { action: "Bold / Italic", keys: "Ctrl+B / Ctrl+I" },
          { action: "Insert Link", keys: "Ctrl+K" },
          { action: "Smart Link Paste (with selection)", keys: "Ctrl+V", note: "Pastes URL as [selected](url)" },
          { action: "Inline Code", keys: "Ctrl+`" },
          { action: "Slash Commands", keys: "/", note: "At start of a line" },
          { action: "Move Line Up / Down", keys: "Alt+Up / Alt+Down" },
          { action: "Duplicate Line", keys: "Shift+Alt+Down" },
          { action: "Join Lines", keys: "Ctrl+J" },
          { action: "Undo / Redo", keys: "Ctrl+Z / Ctrl+Y" },
        ],
      },
      {
        category: "Navigation & Search",
        items: [
          { action: "Command Palette", keys: k("palette", "Ctrl+Shift+P") },
          { action: "Find / Replace in File", keys: "Ctrl+F" },
          { action: "Search in Workspace Folder", keys: "Ctrl+Shift+F" },
          { action: "Keyboard Shortcuts Cheatsheet", keys: "Ctrl+/ or F1" },
        ],
      },
      {
        category: "View & Writing Modes",
        items: [
          { action: "Cycle Edit / Split / Preview", keys: "Ctrl+E" },
          { action: "Toggle Explorer Sidebar", keys: "Ctrl+\\" },
          { action: "Toggle Zen Mode", keys: "F11" },
          { action: "Open Settings", keys: "Ctrl+Shift+," },
        ],
      },
    ];

    if ($settings.keymapMode === "vim") {
      base.push({
        category: "Vim Keymap Active",
        items: [
          { action: "Normal / Insert Mode", keys: "Esc / i" },
          { action: "Navigate Motions", keys: "h j k l · w b e · gg G" },
          { action: "Search / Next Match", keys: "/query · n / N" },
          { action: "Save Buffer (:w)", keys: "Ctrl+S" },
        ],
      });
    } else if ($settings.keymapMode === "emacs") {
      base.push({
        category: "Emacs Keymap Active",
        items: [
          { action: "Line Start / End", keys: "Ctrl+A / Ctrl+E" },
          { action: "Move Char / Line", keys: "Ctrl+F B N P" },
          { action: "Kill Line / Undo", keys: "Ctrl+K / Ctrl+_" },
          { action: "Incremental Search", keys: "Ctrl+S / Ctrl+R" },
        ],
      });
    }

    const q = query.trim().toLowerCase();
    if (!q) return base;
    return base
      .map((g) => ({
        category: g.category,
        items: g.items.filter(
          (it) =>
            it.action.toLowerCase().includes(q) ||
            it.keys.toLowerCase().includes(q) ||
            (it.note?.toLowerCase().includes(q) ?? false)
        ),
      }))
      .filter((g) => g.items.length > 0);
  });
</script>

<svelte:window
  onkeydown={(e) => {
    if (visible && e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      onclose?.();
    }
  }}
/>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="sc-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="sc-dialog" transition:fly={{ y: -12, duration: 140 }} role="dialog" aria-label="Keyboard Shortcuts" aria-modal="true">
    <div class="sc-head">
      <div>
        <h2>Keyboard Shortcuts</h2>
        <p class="sc-sub">Keymap: <strong>{$settings.keymapMode.toUpperCase()}</strong></p>
      </div>
      <button type="button" class="sc-close" onclick={onclose} aria-label="Close shortcuts">×</button>
    </div>

    <div class="sc-search">
      <input
        bind:this={searchEl}
        bind:value={query}
        type="text"
        placeholder="Filter shortcuts or actions…"
        aria-label="Filter shortcuts"
      />
    </div>

    <div class="sc-body">
      {#if groups.length === 0}
        <p class="sc-empty">No shortcuts match "{query}".</p>
      {:else}
        {#each groups as grp (grp.category)}
          <section class="sc-group">
            <h3>{grp.category}</h3>
            <div class="sc-list">
              {#each grp.items as row (row.action)}
                <div class="sc-row">
                  <div class="sc-left">
                    <span class="sc-act">{row.action}</span>
                    {#if row.note}<span class="sc-note">{row.note}</span>{/if}
                  </div>
                  <kbd class="sc-kbd">{row.keys}</kbd>
                </div>
              {/each}
            </div>
          </section>
        {/each}
      {/if}
    </div>
  </div>
{/if}

<style>
  .sc-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.62);
    z-index: 260;
  }

  .sc-dialog {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 620px;
    max-width: 92vw;
    max-height: 82vh;
    background: var(--color-surface);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .sc-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 14px 18px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }

  .sc-head h2 {
    margin: 0;
    font-size: 15px;
  }

  .sc-sub {
    margin: 2px 0 0;
    font-size: 11.5px;
    color: var(--color-muted);
  }

  .sc-close {
    border: none;
    background: transparent;
    color: var(--color-muted);
    font-size: 20px;
    cursor: pointer;
    padding: 0 6px;
  }

  .sc-search {
    padding: 10px 18px;
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .sc-search input {
    width: 100%;
    padding: 7px 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-input-bg, var(--color-bg));
    color: var(--color-text);
    font-size: 12.5px;
    outline: none;
  }

  .sc-search input:focus {
    border-color: var(--color-accent);
  }

  .sc-body {
    flex: 1;
    overflow-y: auto;
    padding: 14px 18px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .sc-group h3 {
    margin: 0 0 8px;
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--color-muted);
  }

  .sc-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .sc-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid var(--color-border-subtle);
    background: var(--color-surface-elevated);
  }

  .sc-left {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .sc-act {
    font-size: 12.5px;
    color: var(--color-text);
  }

  .sc-note {
    font-size: 11px;
    color: var(--color-muted);
  }

  .sc-kbd {
    padding: 3px 7px;
    border-radius: 5px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    font-family: var(--font-mono);
    font-size: 11px;
    color: var(--color-text-secondary);
    white-space: nowrap;
  }

  .sc-empty {
    margin: 24px 0;
    text-align: center;
    color: var(--color-muted);
    font-size: 13px;
  }
</style>
