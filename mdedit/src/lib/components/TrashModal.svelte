<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { fade, fly } from "svelte/transition";
  import { toast } from "../stores/toast";

  interface TrashItemMeta {
    id: string;
    name: string;
    original_path: string;
    is_dir: boolean;
    trashed_at_ms: number;
  }

  interface Props {
    visible?: boolean;
    onclose?: () => void;
    onrestored?: (path: string) => void;
  }

  let { visible = false, onclose, onrestored }: Props = $props();
  let items = $state<TrashItemMeta[]>([]);
  let loading = $state(false);

  async function refresh() {
    loading = true;
    try {
      items = await invoke<TrashItemMeta[]>("list_trash");
    } catch {
      items = [];
    } finally {
      loading = false;
    }
  }

  async function restore(id: string) {
    try {
      const path = await invoke<string>("restore_trash_item", { id });
      toast.success(`Restored "${path.split(/[\\/]/).pop()}"`);
      await refresh();
      onrestored?.(path);
    } catch (e) {
      toast.error(`Restore failed: ${e}`);
    }
  }

  async function emptyAll() {
    try {
      await invoke("empty_trash");
      items = [];
      toast.info("Trash emptied");
    } catch (e) {
      toast.error(`Failed to empty trash: ${e}`);
    }
  }

  $effect(() => {
    if (visible) refresh();
  });
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="tr-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="tr-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Trash" aria-modal="true">
    <div class="tr-header">
      <div>
        <h2>Trash & Restore</h2>
        <p class="tr-sub">{items.length} item{items.length === 1 ? "" : "s"}</p>
      </div>
      <div class="tr-actions">
        {#if items.length > 0}
          <button type="button" class="danger-btn" onclick={emptyAll}>Empty Trash</button>
        {/if}
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
      </div>
    </div>

    <div class="tr-body">
      {#if loading}
        <p class="muted">Loading…</p>
      {:else if items.length === 0}
        <div class="empty-illustration">
          <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round">
            <polyline points="3 6 5 6 21 6"/>
            <path d="M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6"/>
            <path d="M10 11v6"/><path d="M14 11v6"/>
          </svg>
          <p>Trash is empty</p>
        </div>
      {:else}
        {#each items as item (item.id)}
          <div class="tr-row">
            <div class="tr-info">
              <div class="tr-name">{item.is_dir ? "📁" : "📄"} {item.name}</div>
              <div class="tr-path">{item.original_path} · {new Date(item.trashed_at_ms).toLocaleString()}</div>
            </div>
            <button type="button" class="restore-btn" onclick={() => restore(item.id)}>Restore</button>
          </div>
        {/each}
      {/if}
    </div>
  </div>
{/if}

<style>
  .tr-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .tr-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 620px; max-width: 94vw; max-height: 78vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .tr-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .tr-header h2 { margin: 0; font-size: 15.5px; }
  .tr-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .tr-actions { display: flex; gap: 8px; align-items: center; }
  .danger-btn {
    padding: 5px 10px; border: 1px solid var(--color-danger); border-radius: 6px;
    background: var(--color-danger-bg); color: var(--color-danger); font-size: 12px; cursor: pointer;
  }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .tr-body { flex: 1; overflow-y: auto; padding: 12px 16px; display: flex; flex-direction: column; gap: 8px; }
  .empty-illustration {
    display: flex; flex-direction: column; align-items: center; justify-content: center;
    padding: 40px 16px; color: var(--color-muted); gap: 10px; font-size: 13px;
  }
  .tr-row {
    display: flex; justify-content: space-between; align-items: center; gap: 12px;
    padding: 8px 12px; border: 1px solid var(--color-border); border-radius: 8px;
    background: var(--color-surface-elevated);
  }
  .tr-info { min-width: 0; }
  .tr-name { font-size: 13px; font-weight: 500; }
  .tr-path { font-size: 11px; color: var(--color-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .restore-btn {
    padding: 5px 12px; border: 1px solid var(--color-accent); border-radius: 6px;
    background: var(--color-accent-subtle); color: var(--color-accent); font-size: 12px; cursor: pointer; flex-shrink: 0;
  }
  .muted { color: var(--color-muted); font-size: 12.5px; padding: 12px; }
</style>
