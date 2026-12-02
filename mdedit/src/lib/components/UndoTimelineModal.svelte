<script lang="ts">
  import { fade, fly } from "svelte/transition";

  export interface UndoCheckpoint {
    id: number;
    timestamp: number;
    content: string;
    lineCount: number;
  }

  interface Props {
    visible?: boolean;
    checkpoints?: UndoCheckpoint[];
    onclose?: () => void;
    onrestore?: (content: string) => void;
  }

  let { visible = false, checkpoints = [], onclose, onrestore }: Props = $props();
  let selectedIdx = $state(0);

  $effect(() => {
    if (visible) selectedIdx = Math.max(0, checkpoints.length - 1);
  });

  const active = $derived(checkpoints[selectedIdx] ?? null);
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="undo-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="undo-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Visual Undo Timeline" aria-modal="true">
    <div class="undo-header">
      <div>
        <h2>Visual Undo Timeline</h2>
        <p class="undo-sub">Scrub through session checkpoints ({checkpoints.length} captured)</p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    {#if checkpoints.length === 0}
      <p class="empty">Start typing to capture edit checkpoints in this session.</p>
    {:else}
      <div class="slider-bar">
        <input
          type="range"
          min="0"
          max={checkpoints.length - 1}
          bind:value={selectedIdx}
          aria-label="Timeline position"
        />
        {#if active}
          <span class="time-badge">
            {new Date(active.timestamp).toLocaleTimeString()} · {active.lineCount} lines
          </span>
        {/if}
      </div>

      <div class="undo-body">
        <div class="cp-list">
          {#each [...checkpoints].reverse() as cp, revIdx (cp.id)}
            {@const idx = checkpoints.length - 1 - revIdx}
            <button
              type="button"
              class:active={idx === selectedIdx}
              onclick={() => { selectedIdx = idx; }}
            >
              <span>#{idx + 1} · {new Date(cp.timestamp).toLocaleTimeString()}</span>
              <small>{cp.lineCount} lines</small>
            </button>
          {/each}
        </div>
        <pre class="cp-preview">{active?.content ?? ""}</pre>
      </div>

      <div class="undo-footer">
        <button type="button" class="btn-sec" onclick={onclose}>Cancel</button>
        <button
          type="button"
          class="btn-primary"
          onclick={() => {
            if (active) {
              onrestore?.(active.content);
              onclose?.();
            }
          }}
        >Restore Checkpoint</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .undo-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .undo-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 780px; max-width: 94vw; height: 540px; max-height: 85vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .undo-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .undo-header h2 { margin: 0; font-size: 15.5px; }
  .undo-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .empty { padding: 24px; color: var(--color-muted); font-size: 13px; }
  .slider-bar {
    display: flex; align-items: center; gap: 12px;
    padding: 10px 18px; border-bottom: 1px solid var(--color-border);
  }
  .slider-bar input[type="range"] { flex: 1; accent-color: var(--color-accent); }
  .time-badge { font-size: 12px; color: var(--color-muted); font-variant-numeric: tabular-nums; }
  .undo-body { flex: 1; display: flex; overflow: hidden; }
  .cp-list {
    width: 210px; border-right: 1px solid var(--color-border); overflow-y: auto; padding: 8px;
    display: flex; flex-direction: column; gap: 4px;
  }
  .cp-list button {
    display: flex; flex-direction: column; gap: 2px; text-align: left;
    padding: 6px 8px; border: 1px solid transparent; border-radius: 6px;
    background: transparent; color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .cp-list button small { color: var(--color-muted); font-size: 11px; }
  .cp-list button.active { background: var(--color-accent-subtle); border-color: var(--color-accent); }
  .cp-preview {
    flex: 1; margin: 0; padding: 14px; overflow: auto;
    font-family: var(--font-mono); font-size: 12px; line-height: 1.5; white-space: pre-wrap;
  }
  .undo-footer {
    display: flex; justify-content: flex-end; gap: 8px;
    padding: 12px 18px; border-top: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .btn-sec {
    padding: 6px 12px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .btn-primary {
    padding: 6px 14px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
</style>
