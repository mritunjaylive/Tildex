<script lang="ts">
  import { fade, fly } from "svelte/transition";

  export interface PrintOptions {
    mode: "pdf" | "print";
    pageSize: "A4" | "letter" | "legal";
    margins: "narrow" | "normal" | "wide";
    scale: number;
    includeHeader: boolean;
    includeBrowserHeaders: boolean;
    forceLightPaper: boolean;
  }

  interface Props {
    visible?: boolean;
    docTitle?: string;
    onclose?: () => void;
    onprint?: (options: PrintOptions) => void;
  }

  let { visible = false, docTitle = "Untitled", onclose, onprint }: Props = $props();

  let pageSize: PrintOptions["pageSize"] = $state("A4");
  let margins: PrintOptions["margins"] = $state("normal");
  let scale = $state(1);
  let includeHeader = $state(false);
  let includeBrowserHeaders = $state(false);
  let forceLightPaper = $state(true);

  function submitPrint(mode: "pdf" | "print" = "pdf") {
    onprint?.({ mode, pageSize, margins, scale, includeHeader, includeBrowserHeaders, forceLightPaper });
    onclose?.();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (!visible) return;
    if (e.key === "Escape") {
      e.preventDefault();
      onclose?.();
    } else if (e.key === "Enter") {
      e.preventDefault();
      submitPrint();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="print-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="print-dialog" transition:fly={{ y: -12, duration: 160 }} role="dialog" aria-label="Print and PDF Options" aria-modal="true">
    <div class="print-header">
      <div>
        <h2>Print / Export PDF</h2>
        <p class="print-subtitle">{docTitle}</p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close print options">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
      </button>
    </div>

    <div class="print-body">
      <label class="row">
        <span>Page size</span>
        <select bind:value={pageSize}>
          <option value="A4">A4 (210 × 297 mm)</option>
          <option value="letter">US Letter (8.5 × 11 in)</option>
          <option value="legal">US Legal (8.5 × 14 in)</option>
        </select>
      </label>

      <label class="row">
        <span>Margins</span>
        <select bind:value={margins}>
          <option value="narrow">Narrow (12 mm)</option>
          <option value="normal">Normal (20 mm)</option>
          <option value="wide">Wide (28 mm)</option>
        </select>
      </label>

      <label class="row">
        <span>Font scale</span>
        <select bind:value={scale}>
          <option value={0.9}>Compact (90%)</option>
          <option value={1}>Standard (100%)</option>
          <option value={1.1}>Large (110%)</option>
        </select>
      </label>

      <label class="row">
        <span>Show document title header</span>
        <input type="checkbox" class="toggle" bind:checked={includeHeader} />
      </label>

      <label class="row">
        <span>Show browser date/time & URL footer</span>
        <input type="checkbox" class="toggle" bind:checked={includeBrowserHeaders} />
      </label>

      <label class="row">
        <span>White paper theme (recommended)</span>
        <input type="checkbox" class="toggle" bind:checked={forceLightPaper} />
      </label>

      <div class="print-preview-wrap" aria-label="Visual page preview">
        <div
          class="page-sheet"
          class:light={forceLightPaper}
          style="padding: {margins === 'narrow' ? '10px' : margins === 'wide' ? '22px' : '16px'}; aspect-ratio: {pageSize === 'letter' ? '8.5 / 11' : pageSize === 'legal' ? '8.5 / 14' : '210 / 297'}; font-size: {Math.round(10 * scale)}px;"
        >
          {#if includeHeader}
            <div class="sheet-hdr">{docTitle}</div>
          {/if}
          <div class="sheet-h1">Document Heading Preview</div>
          <div class="sheet-p">Live visual page frame ({pageSize.toUpperCase()}, {margins} margins, {Math.round(scale * 100)}% scale).</div>
          <div class="sheet-lines"></div>
        </div>
      </div>
    </div>

    <div class="print-footer">
      <button type="button" class="btn-secondary" onclick={onclose}>Cancel</button>
      <button type="button" class="btn-secondary" onclick={() => submitPrint("print")}>Print…</button>
      <button type="button" class="btn-primary" onclick={() => submitPrint("pdf")}>Save PDF…</button>
    </div>
  </div>
{/if}

<style>
  .print-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.52);
    z-index: 250;
  }

  .print-dialog {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: 440px;
    max-width: 92vw;
    background: var(--color-surface);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 12px;
    box-shadow: 0 20px 56px rgba(0, 0, 0, 0.45);
    z-index: 251;
    overflow: hidden;
  }

  .print-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }

  .print-header h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
  }

  .print-subtitle {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--color-muted);
    max-width: 320px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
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

  .print-body {
    padding: 16px 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 13px;
  }

  .row select {
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-input-bg);
    color: var(--color-text);
    font-size: 12.5px;
    min-width: 175px;
  }

  .toggle {
    width: 16px;
    height: 16px;
    accent-color: var(--color-accent);
    cursor: pointer;
  }

  .print-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 20px;
    border-top: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }

  .btn-secondary, .btn-primary {
    padding: 6px 14px;
    border-radius: 6px;
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
  }

  .btn-secondary {
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    color: var(--color-text);
  }

  .btn-secondary:hover {
    background: var(--color-hover);
  }

  .btn-primary {
    border: 1px solid var(--color-accent);
    background: var(--color-accent);
    color: #fff;
  }

  .btn-primary:hover {
    filter: brightness(1.08);
  }

  .print-preview-wrap {
    display: flex;
    justify-content: center;
    padding: 10px;
    border-radius: 8px;
    background: var(--color-bg);
    border: 1px solid var(--color-border-subtle);
  }

  .page-sheet {
    width: 132px;
    border: 1px solid var(--color-border);
    border-radius: 3px;
    background: var(--color-preview-bg);
    color: var(--color-preview-text);
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
    overflow: hidden;
  }

  .page-sheet.light {
    background: #ffffff;
    color: #18181b;
  }

  .sheet-hdr {
    font-size: 7px;
    opacity: 0.65;
    border-bottom: 1px solid rgba(128, 128, 128, 0.25);
    padding-bottom: 2px;
    margin-bottom: 5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .sheet-h1 {
    font-weight: 700;
    margin-bottom: 4px;
  }

  .sheet-p {
    font-size: 0.8em;
    opacity: 0.8;
    line-height: 1.35;
  }
</style>
