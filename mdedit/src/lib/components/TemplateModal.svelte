<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { DOCUMENT_TEMPLATES, type DocTemplate } from "../templates";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
    onselect?: (template: DocTemplate) => void;
  }

  let { visible = false, onclose, onselect }: Props = $props();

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
  <div class="tpl-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="tpl-dialog" transition:fly={{ y: -12, duration: 160 }} role="dialog" aria-label="New from Template" aria-modal="true">
    <div class="tpl-header">
      <div>
        <h2>New from Template</h2>
        <p class="tpl-subtitle">Choose a starter structure to open in a new tab</p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close templates">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
      </button>
    </div>

    <div class="tpl-grid">
      {#each DOCUMENT_TEMPLATES as tpl (tpl.id)}
        <button
          type="button"
          class="tpl-card"
          onclick={() => { onselect?.(tpl); onclose?.(); }}
        >
          <div class="tpl-card-top">
            <span class="tpl-title">{tpl.title}</span>
            <span class="tpl-badge">{tpl.badge}</span>
          </div>
          <p class="tpl-desc">{tpl.description}</p>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .tpl-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.52);
    z-index: 250;
  }

  .tpl-dialog {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 560px;
    max-width: 94vw;
    max-height: 82vh;
    background: var(--color-surface);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 12px;
    box-shadow: 0 20px 56px rgba(0, 0, 0, 0.45);
    z-index: 251;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .tpl-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }

  .tpl-header h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .tpl-subtitle {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--color-muted);
  }

  .close-btn {
    border: none;
    background: transparent;
    color: var(--color-muted);
    cursor: pointer;
    padding: 4px;
    border-radius: 6px;
  }

  .close-btn:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .tpl-grid {
    padding: 16px 20px;
    display: grid;
    grid-template-columns: 1fr;
    gap: 10px;
    overflow-y: auto;
  }

  .tpl-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 12px 14px;
    border: 1px solid var(--color-border);
    border-radius: 8px;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    text-align: left;
    cursor: pointer;
    transition: border-color 120ms ease, background 120ms ease;
  }

  .tpl-card:hover {
    border-color: var(--color-accent);
    background: var(--color-accent-subtle);
  }

  .tpl-card-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }

  .tpl-title {
    font-size: 13.5px;
    font-weight: 600;
  }

  .tpl-badge {
    font-size: 11px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    font-weight: 500;
  }

  .tpl-desc {
    margin: 0;
    font-size: 12px;
    color: var(--color-muted);
    line-height: 1.4;
  }
</style>
