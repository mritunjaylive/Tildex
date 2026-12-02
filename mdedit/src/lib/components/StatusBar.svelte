<script lang="ts">
  interface Props {
    line?: number;
    col?: number;
    wordCount?: number;
    charCount?: number;
    lineCount?: number;
    selectionCount?: number;
    selectionWords?: number;
    docWordGoal?: number;
    pomoDisplay?: string | null;
    saveStatus?: "saved" | "unsaved" | "saving";
    filePath?: string | null;
    isPlainText?: boolean;
    onOpenStats?: () => void;
    onSwitchToEdit?: () => void;
  }

  let {
    line = 1,
    col = 1,
    wordCount = 0,
    charCount = 0,
    lineCount = 0,
    selectionCount = 0,
    selectionWords = 0,
    docWordGoal = 1000,
    pomoDisplay = null,
    saveStatus = "saved",
    filePath = null,
    isPlainText = false,
    onOpenStats,
    onSwitchToEdit,
  }: Props = $props();

  const readingTime = $derived(Math.max(1, Math.round(wordCount / 200)));

  const statusLabel = $derived(
    saveStatus === "saved"
      ? "Saved"
      : saveStatus === "saving"
        ? "Saving…"
        : "Unsaved"
  );
</script>

<footer class="status-bar" aria-label="Status bar">
  <span class="status-item status-pill" title="Save status" aria-live="polite">
    <span
      class="status-dot"
      class:saved={saveStatus === "saved"}
      class:saving={saveStatus === "saving"}
      class:unsaved={saveStatus === "unsaved"}
    ></span>
    {statusLabel}
  </span>

  {#if filePath}
    <span class="status-sep">·</span>
    <span class="status-item file-path" title={filePath}>
      {filePath.split(/[\\/]/).pop()}
    </span>
  {/if}

  <span class="status-spacer"></span>

  {#if selectionCount > 0}
    <span class="status-item" title="Selection">
      {selectionWords} words ({selectionCount} chars) selected
    </span>
    <span class="status-sep">·</span>
  {/if}

  {#if pomoDisplay}
    <button type="button" class="status-btn" title="Pomodoro timer" onclick={() => onOpenStats?.()}>
      ⏱ {pomoDisplay}
    </button>
    <span class="status-sep">·</span>
  {/if}

  <button type="button" class="status-btn" title="Writing Goals & Readability" onclick={() => onOpenStats?.()}>
    {wordCount}/{docWordGoal} words
  </button>
  <span class="status-sep">·</span>
  <span class="status-item" title="Character count">{charCount} chars</span>
  <span class="status-sep">·</span>
  <span class="status-item" title="Line count">{lineCount} lines</span>
  <span class="status-sep">·</span>
  <span class="status-item" title="Estimated reading time">{readingTime} min read</span>
  <span class="status-sep">·</span>
  <span class="status-item" title="Cursor position">
    Ln {line}, Col {col}
  </span>
  <span class="status-sep">·</span>
  <button
    type="button"
    class="status-btn"
    title={isPlainText ? "Plain Text (.txt) detected — click to edit" : "Markdown document"}
    onclick={() => onSwitchToEdit?.()}
  >
    {isPlainText ? "Plain Text (.txt)" : "Markdown"}
  </button>
</footer>

<style>
  .status-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
    background: var(--color-statusbar-bg);
    color: var(--color-statusbar-text);
    border-top: 1px solid var(--color-border);
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
    flex-shrink: 0;
    user-select: none;
    height: var(--ui-statusbar-height, 26px);
  }

  .status-item {
    white-space: nowrap;
  }

  .status-btn {
    border: none;
    background: transparent;
    color: inherit;
    padding: 0 3px;
    font-size: inherit;
    cursor: pointer;
    white-space: nowrap;
    border-radius: 3px;
  }

  .status-btn:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .status-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-weight: 500;
    color: var(--color-text);
  }

  .status-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .status-dot.saved {
    background: var(--color-success);
  }

  .status-dot.saving {
    background: var(--color-accent);
  }

  .status-dot.unsaved {
    background: var(--color-dirty);
  }

  .file-path {
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .status-sep {
    opacity: 0.45;
  }

  .status-spacer {
    flex: 1;
  }
</style>
