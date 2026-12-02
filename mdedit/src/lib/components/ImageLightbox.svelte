<script lang="ts">
  import { fade } from "svelte/transition";

  interface Props {
    src?: string | null;
    alt?: string;
    onclose?: () => void;
  }

  let { src = null, alt = "", onclose }: Props = $props();
  let zoom = $state(1);

  $effect(() => {
    if (src) zoom = 1;
  });

  function handleKeydown(e: KeyboardEvent) {
    if (!src) return;
    if (e.key === "Escape") { e.preventDefault(); onclose?.(); }
    else if (e.key === "+" || e.key === "=") { zoom = Math.min(4, +(zoom + 0.25).toFixed(2)); }
    else if (e.key === "-") { zoom = Math.max(0.25, +(zoom - 0.25).toFixed(2)); }
    else if (e.key === "0") { zoom = 1; }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if src}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="lightbox" transition:fade={{ duration: 120 }} onclick={onclose} role="dialog" aria-label="Image Lightbox" aria-modal="true">
    <div class="lb-controls" onclick={(e) => e.stopPropagation()}>
      <button type="button" onclick={() => { zoom = Math.max(0.25, +(zoom - 0.25).toFixed(2)); }} aria-label="Zoom out">−</button>
      <span>{Math.round(zoom * 100)}%</span>
      <button type="button" onclick={() => { zoom = Math.min(4, +(zoom + 0.25).toFixed(2)); }} aria-label="Zoom in">+</button>
      <button type="button" onclick={() => { zoom = 1; }} aria-label="Reset zoom">1:1</button>
      <button type="button" class="close" onclick={onclose} aria-label="Close lightbox">×</button>
    </div>

    <div class="lb-stage" onclick={(e) => e.stopPropagation()}>
      <img {src} {alt} style="transform: scale({zoom});" />
    </div>

    {#if alt}
      <div class="lb-caption">{alt}</div>
    {/if}
  </div>
{/if}

<style>
  .lightbox {
    position: fixed;
    inset: 0;
    z-index: 650;
    background: rgba(0, 0, 0, 0.86);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 24px;
  }

  .lb-controls {
    position: fixed;
    top: 16px;
    right: 20px;
    display: flex;
    align-items: center;
    gap: 6px;
    background: rgba(20, 20, 20, 0.9);
    border: 1px solid #333;
    border-radius: 8px;
    padding: 5px 8px;
    color: #fff;
    font-size: 12px;
    z-index: 652;
  }

  .lb-controls button {
    border: 1px solid #444;
    background: #1f1f1f;
    color: #fff;
    border-radius: 5px;
    padding: 3px 9px;
    cursor: pointer;
  }

  .lb-controls button:hover {
    background: #333;
  }

  .lb-stage {
    max-width: 92vw;
    max-height: 82vh;
    overflow: auto;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .lb-stage img {
    max-width: 88vw;
    max-height: 78vh;
    object-fit: contain;
    transition: transform 120ms ease;
    border-radius: 6px;
  }

  .lb-caption {
    margin-top: 12px;
    color: #d4d4d4;
    font-size: 13px;
    max-width: 80vw;
    text-align: center;
  }
</style>
