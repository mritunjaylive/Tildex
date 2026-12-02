<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { fade, fly } from "svelte/transition";

  interface SnapshotMeta {
    id: string;
    timestamp_ms: number;
    size_bytes: number;
    line_count: number;
  }

  interface DiffLine {
    kind: "equal" | "insert" | "delete";
    old_line: number | null;
    new_line: number | null;
    text: string;
  }

  interface SnapshotDiffResult {
    snapshot_content: string;
    diff_lines: DiffLine[];
    truncated: boolean;
  }

  interface Props {
    visible?: boolean;
    filePath?: string | null;
    currentContent?: string;
    onclose?: () => void;
    onrestore?: (content: string) => void;
  }

  let { visible = false, filePath = null, currentContent = "", onclose, onrestore }: Props = $props();

  let snapshots = $state<SnapshotMeta[]>([]);
  let selectedId = $state<string | null>(null);
  let diffResult = $state<SnapshotDiffResult | null>(null);
  let loading = $state(false);
  let onlyChanges = $state(false);
  let sideBySide = $state(false);
  let diffRenderLimit = $state(400);

  async function loadSnapshots() {
    if (!filePath) {
      snapshots = [];
      diffResult = null;
      return;
    }
    loading = true;
    try {
      snapshots = await invoke<SnapshotMeta[]>("list_snapshots", { filePath });
      if (snapshots.length > 0 && (!selectedId || !snapshots.some((s) => s.id === selectedId))) {
        await selectSnapshot(snapshots[0].id);
      } else if (snapshots.length === 0) {
        diffResult = null;
      }
    } catch {
      snapshots = [];
    } finally {
      loading = false;
    }
  }

  async function selectSnapshot(id: string) {
    if (!filePath) return;
    selectedId = id;
    diffRenderLimit = 400;
    try {
      diffResult = await invoke<SnapshotDiffResult>("get_snapshot_diff", {
        filePath,
        snapshotId: id,
        currentContent,
      });
    } catch {
      diffResult = null;
    }
  }

  async function takeManualSnapshot() {
    if (!filePath) return;
    await invoke("save_snapshot", { filePath, content: currentContent });
    await loadSnapshots();
  }

  $effect(() => {
    if (visible && filePath) {
      loadSnapshots();
    }
  });

  function formatTime(ms: number): string {
    return new Date(ms).toLocaleString();
  }

  const displayedDiff = $derived(
    diffResult
      ? onlyChanges
        ? diffResult.diff_lines.filter((l) => l.kind !== "equal")
        : diffResult.diff_lines
      : []
  );
  const visibleDiff = $derived(displayedDiff.slice(0, diffRenderLimit));

  function handleKeydown(e: KeyboardEvent) {
    if (visible && e.key === "Escape") {
      e.preventDefault();
      onclose?.();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="hist-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="hist-dialog" transition:fly={{ y: -12, duration: 160 }} role="dialog" aria-label="Version History" aria-modal="true">
    <div class="hist-header">
      <div>
        <h2>Version History & Diff</h2>
        <p class="hist-sub">{filePath ?? "Save file first to track local snapshots"}</p>
      </div>
      <div class="hist-actions">
        {#if filePath}
          <button type="button" class="btn-sec" onclick={takeManualSnapshot}>Save Snapshot</button>
        {/if}
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close version history">×</button>
      </div>
    </div>

    <div class="hist-body">
      <div class="snap-list">
        {#if !filePath}
          <p class="empty-msg">Snapshots are recorded when saving files to disk.</p>
        {:else if loading}
          <p class="empty-msg">Loading snapshots…</p>
        {:else if snapshots.length === 0}
          <p class="empty-msg">No saved snapshots yet. Click <strong>Save Snapshot</strong> or press Ctrl+S.</p>
        {:else}
          {#each snapshots as snap (snap.id)}
            <button
              type="button"
              class="snap-item"
              class:active={snap.id === selectedId}
              onclick={() => selectSnapshot(snap.id)}
            >
              <span class="snap-time">{formatTime(snap.timestamp_ms)}</span>
              <span class="snap-meta">{snap.line_count} lines · {snap.size_bytes} B</span>
            </button>
          {/each}
        {/if}
      </div>

      <div class="diff-pane">
        {#if diffResult}
          <div class="diff-toolbar">
            <div class="diff-toggles">
              <label class="only-changes">
                <input type="checkbox" bind:checked={onlyChanges} />
                Only show changed lines
              </label>
              <label class="only-changes">
                <input type="checkbox" bind:checked={sideBySide} />
                Side-by-side diff
              </label>
            </div>
            <button
              type="button"
              class="btn-primary"
              onclick={() => {
                if (diffResult) {
                  onrestore?.(diffResult.snapshot_content);
                  onclose?.();
                }
              }}
            >
              Restore This Snapshot
            </button>
          </div>
          {#if sideBySide}
            <div class="diff-sbs">
              <div class="sbs-col">
                <div class="sbs-head">Snapshot</div>
                {#each visibleDiff.filter((l) => l.kind !== "insert") as line, idx (idx)}
                  <div class="diff-line {line.kind}">
                    <span class="ln">{line.old_line ?? ""}</span>
                    <span class="txt">{line.text}</span>
                  </div>
                {/each}
              </div>
              <div class="sbs-col">
                <div class="sbs-head">Current Buffer</div>
                {#each visibleDiff.filter((l) => l.kind !== "delete") as line, idx (idx)}
                  <div class="diff-line {line.kind}">
                    <span class="ln">{line.new_line ?? ""}</span>
                    <span class="txt">{line.text}</span>
                  </div>
                {/each}
              </div>
            </div>
          {:else}
            <div class="diff-lines">
              {#each visibleDiff as line, idx (idx)}
                <div class="diff-line {line.kind}">
                  <span class="ln">{line.old_line ?? ""}</span>
                  <span class="ln">{line.new_line ?? ""}</span>
                  <span class="sigil">{line.kind === "insert" ? "+" : line.kind === "delete" ? "-" : " "}</span>
                  <span class="txt">{line.text}</span>
                </div>
              {/each}
            </div>
          {/if}
          {#if displayedDiff.length > diffRenderLimit}
            <button
              type="button"
              class="btn-sec"
              style="margin-top: 8px; align-self: flex-start;"
              onclick={() => { diffRenderLimit += 400; }}
            >
              Show next 400 diff lines ({displayedDiff.length - diffRenderLimit} remaining)
            </button>
          {/if}
        {:else}
          <p class="empty-msg">Select a snapshot to view differences against your current buffer.</p>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .hist-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .hist-dialog {
    position: fixed;
    top: 50%; left: 50%;
    transform: translate(-50%, -50%);
    width: 880px; max-width: 94vw; height: 600px; max-height: 86vh;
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
  .hist-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }
  .hist-header h2 { margin: 0; font-size: 15.5px; }
  .hist-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .hist-actions { display: flex; align-items: center; gap: 8px; }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; padding: 0 6px; }
  .btn-sec {
    padding: 5px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .btn-primary {
    padding: 5px 12px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
  .hist-body { display: flex; flex: 1; overflow: hidden; }
  .snap-list {
    width: 240px; border-right: 1px solid var(--color-border); overflow-y: auto; padding: 8px;
    display: flex; flex-direction: column; gap: 4px;
  }
  .snap-item {
    display: flex; flex-direction: column; gap: 2px; padding: 8px 10px;
    border: 1px solid transparent; border-radius: 6px; background: transparent;
    color: var(--color-text); text-align: left; cursor: pointer;
  }
  .snap-item:hover { background: var(--color-hover); }
  .snap-item.active { background: var(--color-accent-subtle); border-color: var(--color-accent); }
  .snap-time { font-size: 12px; font-weight: 500; }
  .snap-meta { font-size: 11px; color: var(--color-muted); }
  .diff-pane { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .diff-toolbar {
    display: flex; justify-content: space-between; align-items: center;
    padding: 8px 14px; border-bottom: 1px solid var(--color-border); font-size: 12px;
  }
  .only-changes { display: flex; align-items: center; gap: 6px; cursor: pointer; }
  .diff-toggles { display: flex; align-items: center; gap: 14px; }
  .diff-sbs { flex: 1; display: grid; grid-template-columns: 1fr 1fr; overflow: auto; font-family: var(--font-mono); font-size: 12px; line-height: 1.5; }
  .sbs-col { border-right: 1px solid var(--color-border); overflow-x: auto; }
  .sbs-head { padding: 4px 10px; font-size: 11px; font-weight: 600; color: var(--color-muted); border-bottom: 1px solid var(--color-border-subtle); background: var(--color-surface-elevated); position: sticky; top: 0; }
  .diff-lines {
    flex: 1; overflow: auto; font-family: var(--font-mono); font-size: 12px; line-height: 1.5;
  }
  .diff-line { display: flex; padding: 0 10px; white-space: pre; }
  .diff-line.insert { background: rgba(16, 185, 129, 0.14); }
  .diff-line.delete { background: rgba(239, 68, 68, 0.14); }
  .ln { width: 38px; color: var(--color-muted); text-align: right; padding-right: 8px; user-select: none; flex-shrink: 0; }
  .sigil { width: 14px; user-select: none; color: var(--color-muted); flex-shrink: 0; }
  .txt { flex: 1; }
  .empty-msg { padding: 18px; font-size: 12.5px; color: var(--color-muted); }
</style>
