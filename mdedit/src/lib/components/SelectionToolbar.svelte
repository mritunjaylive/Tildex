<script lang="ts">
  import type { ActiveFormats } from "../editor/format";

  interface Props {
    coords?: { left: number; top: number } | null;
    visible?: boolean;
    activeFormats?: ActiveFormats | null;
    onformat?: (type: string) => void;
    onai?: () => void;
  }

  let { coords = null, visible = false, activeFormats = null, onformat, onai }: Props = $props();
</script>

{#if visible && coords}
  <div
    class="sel-toolbar"
    style="left: {Math.max(12, Math.min(window.innerWidth - 260, coords.left))}px; top: {Math.max(48, coords.top - 40)}px;"
    role="toolbar"
    tabindex="-1"
    aria-label="Selection formatting"
    onmousedown={(e) => e.preventDefault()}
  >
    <button type="button" class:active={!!activeFormats?.bold} aria-pressed={!!activeFormats?.bold} onclick={() => onformat?.("bold")} title="Bold (Ctrl+B)"><strong>B</strong></button>
    <button type="button" class:active={!!activeFormats?.italic} aria-pressed={!!activeFormats?.italic} onclick={() => onformat?.("italic")} title="Italic (Ctrl+I)"><em>I</em></button>
    <button type="button" class:active={!!activeFormats?.code} aria-pressed={!!activeFormats?.code} onclick={() => onformat?.("code")} title="Inline code (Ctrl+`)"><code>`</code></button>
    <button type="button" class:active={!!activeFormats?.highlight} aria-pressed={!!activeFormats?.highlight} onclick={() => onformat?.("highlight")} title="Highlight (==text==)">H</button>
    <button type="button" onclick={() => onformat?.("link")} title="Link">🔗</button>
    <button type="button" class="ai-btn" onclick={() => onai?.()} title="AI Rewrite / Polish">✨ AI</button>
  </div>
{/if}

<style>
  .sel-toolbar {
    position: fixed;
    z-index: 230;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 3px 5px;
    background: var(--color-surface-elevated);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
  }

  .sel-toolbar button {
    border: none;
    background: transparent;
    color: var(--color-text);
    padding: 4px 7px;
    border-radius: 5px;
    font-size: 12px;
    cursor: pointer;
  }

  .sel-toolbar button:hover {
    background: var(--color-hover);
  }

  .sel-toolbar button.active {
    background: var(--color-accent-subtle, color-mix(in srgb, var(--color-accent) 18%, transparent));
    color: var(--color-accent);
  }

  .sel-toolbar .ai-btn {
    color: var(--color-accent);
    font-weight: 600;
  }
</style>
