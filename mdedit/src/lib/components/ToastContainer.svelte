<script lang="ts">
  import { fly, fade } from "svelte/transition";
  import { toast } from "../stores/toast";
</script>

{#if $toast.length > 0}
  <div class="toast-container" role="status" aria-live="polite">
    {#each $toast as item (item.id)}
      <div
        class="toast"
        class:success={item.kind === "success"}
        class:warning={item.kind === "warning"}
        class:error={item.kind === "error"}
        in:fly={{ y: 12, duration: 150 }}
        out:fade={{ duration: 120 }}
      >
        <span class="toast-dot"></span>
        <span class="toast-msg">{item.message}</span>
        {#if item.actionLabel && item.onAction}
          <button
            type="button"
            class="toast-action"
            onclick={() => {
              item.onAction?.();
              toast.dismiss(item.id);
            }}
          >
            {item.actionLabel}
          </button>
        {/if}
        <button
          type="button"
          class="toast-close"
          aria-label="Dismiss notification"
          onclick={() => toast.dismiss(item.id)}
        >
          ×
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .toast-container {
    position: fixed;
    right: 16px;
    bottom: 38px;
    z-index: 600;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 380px;
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 12px;
    border-radius: 8px;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.35);
    font-size: 12.5px;
  }

  .toast-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
    background: var(--color-accent);
  }

  .toast.success .toast-dot { background: var(--color-success); }
  .toast.warning .toast-dot { background: var(--color-dirty); }
  .toast.error .toast-dot { background: var(--color-danger); }

  .toast-msg {
    flex: 1;
    line-height: 1.35;
    word-break: break-word;
  }

  .toast-action {
    background: var(--color-accent);
    color: #ffffff;
    border: none;
    border-radius: 5px;
    padding: 4px 10px;
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
    flex-shrink: 0;
  }

  .toast-action:hover {
    opacity: 0.9;
  }

  .toast-close {
    background: transparent;
    border: none;
    color: var(--color-muted);
    cursor: pointer;
    font-size: 15px;
    line-height: 1;
    padding: 2px 4px;
    border-radius: 4px;
  }

  .toast-close:hover {
    color: var(--color-text);
    background: var(--color-toolbar-hover);
  }
</style>
