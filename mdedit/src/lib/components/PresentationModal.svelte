<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { renderMath } from "../preview/math";
  import { renderMermaid } from "../preview/mermaid";
  import { enhanceCodeBlocks, enhanceCheckboxes, resolvePreviewImages } from "../preview/enhance";

  interface Props {
    visible?: boolean;
    content?: string;
    filePath?: string | null;
    isDark?: boolean;
    onclose?: () => void;
  }

  let { visible = false, content = "", filePath = null, isDark = false, onclose }: Props = $props();

  let slideIndex = $state(0);
  let showNotes = $state(false);
  let autoFit = $state(true);
  let fitScale = $state(1);
  let renderedHtml = $state("");
  let speakerNotes = $state("");
  let stageEl: HTMLElement | undefined = $state();
  let slideContainer: HTMLElement | undefined = $state();
  let enteredFullscreen = false;

  async function enterFullscreen() {
    if (enteredFullscreen) return;
    try {
      const win = getCurrentWindow();
      const alreadyFs = await win.isFullscreen().catch(() => false);
      if (!alreadyFs) {
        await win.setFullscreen(true);
        enteredFullscreen = true;
      }
    } catch {
      try {
        if (!document.fullscreenElement && document.documentElement.requestFullscreen) {
          await document.documentElement.requestFullscreen();
          enteredFullscreen = true;
        }
      } catch {}
    }
    await recomputeFit();
  }

  async function leaveFullscreen() {
    if (!enteredFullscreen) return;
    enteredFullscreen = false;
    try {
      await getCurrentWindow().setFullscreen(false);
    } catch {
      try {
        if (document.fullscreenElement && document.exitFullscreen) {
          await document.exitFullscreen();
        }
      } catch {}
    }
  }

  function exitPresentation() {
    void leaveFullscreen();
    onclose?.();
  }

  onDestroy(() => {
    void leaveFullscreen();
  });

  interface ParsedSlide {
    markdown: string;
    notes: string;
  }

  function splitSlides(src: string): ParsedSlide[] {
    let body = src;
    if (body.startsWith("---\n") || body.startsWith("---\r\n")) {
      const end = body.indexOf("\n---", 3);
      if (end >= 0) {
        body = body.slice(end + 4).replace(/^\r?\n/, "");
      }
    }

    const lines = body.split(/\r?\n/);
    const chunks: string[][] = [[]];
    let inFence = false;
    for (const line of lines) {
      const trimmed = line.trim();
      if (trimmed.startsWith("```") || trimmed.startsWith("~~~")) {
        inFence = !inFence;
      }
      if (!inFence && trimmed === "---") {
        chunks.push([]);
      } else {
        chunks[chunks.length - 1].push(line);
      }
    }

    return chunks
      .map((chunk) => {
        const raw = chunk.join("\n").trim();
        let notes = "";
        const cleaned = raw.replace(/<!--\s*notes?:\s*([\s\S]*?)-->/gi, (_m, n) => {
          notes += (notes ? "\n" : "") + String(n).trim();
          return "";
        }).trim();
        return { markdown: cleaned, notes };
      })
      .filter((s) => s.markdown.length > 0 || s.notes.length > 0);
  }

  const slides = $derived(visible ? splitSlides(content) : []);
  const totalSlides = $derived(slides.length);

  async function recomputeFit() {
    if (!autoFit) {
      fitScale = 1;
      return;
    }
    await tick();
    if (!stageEl || !slideContainer) {
      fitScale = 1;
      return;
    }
    // Reset scale temporarily to measure natural layout dimensions cleanly
    fitScale = 1;
    await tick();
    const availW = Math.max(240, stageEl.clientWidth - 96);
    const availH = Math.max(180, stageEl.clientHeight - 64);
    const contentW = slideContainer.scrollWidth || availW;
    const contentH = slideContainer.scrollHeight || availH;
    const ratio = Math.min(1, availW / contentW, availH / contentH);
    fitScale = Math.max(0.35, +ratio.toFixed(3));
  }

  $effect(() => {
    if (visible) {
      void enterFullscreen();
    } else {
      void leaveFullscreen();
    }
  });

  $effect(() => {
    if (!visible) return;
    if (slideIndex >= totalSlides) slideIndex = Math.max(0, totalSlides - 1);
  });

  $effect(() => {
    if (!visible || totalSlides === 0) return;
    const current = slides[slideIndex];
    speakerNotes = current?.notes ?? "";
    invoke<string>("render_html_body", {
      docId: `slide-${slideIndex}`,
      source: current?.markdown ?? "",
    }).then(async (html) => {
      renderedHtml = html;
      await tick();
      if (slideContainer) {
        await Promise.all([renderMath(slideContainer), renderMermaid(slideContainer, isDark)]);
        enhanceCodeBlocks(slideContainer);
        enhanceCheckboxes(slideContainer);
        resolvePreviewImages(slideContainer, filePath);
      }
      await recomputeFit();
    }).catch(() => {
      renderedHtml = "";
    });
  });

  $effect(() => {
    const _af = autoFit;
    recomputeFit();
  });

  function nextSlide() {
    if (slideIndex < totalSlides - 1) slideIndex++;
  }

  function prevSlide() {
    if (slideIndex > 0) slideIndex--;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (!visible) return;
    if (e.key === "Escape") { e.preventDefault(); exitPresentation(); }
    else if (e.key === "ArrowRight" || e.key === " " || e.key === "PageDown") { e.preventDefault(); nextSlide(); }
    else if (e.key === "ArrowLeft" || e.key === "PageUp") { e.preventDefault(); prevSlide(); }
    else if (e.key === "Home") { e.preventDefault(); slideIndex = 0; }
    else if (e.key === "End") { e.preventDefault(); slideIndex = Math.max(0, totalSlides - 1); }
    else if (e.key.toLowerCase() === "n") { showNotes = !showNotes; }
    else if (e.key.toLowerCase() === "f") { autoFit = !autoFit; }
  }
</script>

<svelte:window onkeydown={handleKeydown} onresize={recomputeFit} />

{#if visible}
  <div class="presentation-overlay" class:dark={isDark} role="dialog" aria-label="Presentation Mode" aria-modal="true">
    <div class="slide-stage" class:autofit={autoFit} bind:this={stageEl}>
      {#if totalSlides === 0}
        <p class="empty-slides">Add Markdown slides separated by <code>---</code>.</p>
      {:else}
        <article
          class="slide-card"
          bind:this={slideContainer}
          style={autoFit ? `zoom: ${fitScale};` : ""}
        >
          {@html renderedHtml}
        </article>
      {/if}
    </div>

    {#if showNotes && speakerNotes}
      <div class="speaker-notes">
        <strong>Speaker Notes:</strong> {speakerNotes}
      </div>
    {/if}

    <div class="slide-controls">
      <div class="progress-bar">
        <div
          class="progress-fill"
          style="width: {totalSlides > 0 ? ((slideIndex + 1) / totalSlides) * 100 : 0}%"
        ></div>
      </div>
      <div class="controls-row">
        <button type="button" onclick={prevSlide} disabled={slideIndex <= 0}>← Prev</button>
        <span class="counter">{totalSlides > 0 ? slideIndex + 1 : 0} / {totalSlides}</span>
        <button type="button" onclick={nextSlide} disabled={slideIndex >= totalSlides - 1}>Next →</button>
        <button type="button" class:active={autoFit} onclick={() => { autoFit = !autoFit; }} title="Toggle Auto-Fit to Screen (F)">
          {autoFit ? "Fit: On" : "Scroll"}
        </button>
        {#if speakerNotes}
          <button type="button" onclick={() => { showNotes = !showNotes; }}>Notes (N)</button>
        {/if}
        <button type="button" class="exit-btn" onclick={exitPresentation}>Exit (Esc)</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .presentation-overlay {
    position: fixed;
    inset: 0;
    z-index: 600;
    background: var(--color-preview-bg, #ffffff);
    color: var(--color-preview-text, #18181b);
    display: flex;
    flex-direction: column;
  }

  .slide-stage {
    flex: 1;
    display: flex;
    flex-direction: column;
    padding: 32px 56px;
    overflow-y: auto;
    overflow-x: hidden;
  }

  .slide-stage.autofit {
    overflow: hidden;
    justify-content: center;
    align-items: center;
  }

  .slide-card {
    width: 100%;
    max-width: 960px;
    margin: auto;
    font-size: 19px;
    line-height: 1.55;
  }

  .slide-card :global(h1) { font-size: 2.1em; margin: 0 0 0.45em; }
  .slide-card :global(h2) { font-size: 1.5em; margin: 0.7em 0 0.35em; }
  .slide-card :global(h3) { font-size: 1.2em; margin: 0.6em 0 0.3em; }
  .slide-card :global(p) { margin: 0 0 0.75em; }
  .slide-card :global(ul), .slide-card :global(ol) { margin: 0 0 0.8em; padding-left: 1.8em; }
  .slide-card :global(li:has(> input[type="checkbox"])),
  .slide-card :global(.task-list-item) {
    list-style: none !important;
  }
  .slide-card :global(ul.contains-task-list) {
    padding-left: 0.4em;
  }
  .slide-card :global(input[type="checkbox"]) {
    margin-right: 0.5em;
  }
  .slide-card :global(table) {
    border-collapse: collapse;
    width: 100%;
    margin: 0 0 0.8em;
    font-size: 0.88em;
  }
  .slide-card :global(th), .slide-card :global(td) {
    border: 1px solid var(--color-border);
    padding: 6px 10px;
  }
  .slide-card :global(th) { background: var(--color-th-bg); }
  .slide-card :global(.code-block-wrapper) {
    margin: 0 0 0.85em;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid var(--color-border);
    background: #121212;
  }
  .slide-card :global(.code-block-header) {
    display: flex;
    justify-content: space-between;
    padding: 4px 10px;
    background: #1a1a1a;
    color: #a3a3a3;
    font-size: 0.65em;
  }
  .slide-card :global(.code-copy-btn) { display: none; }
  .slide-card :global(pre) {
    background: #121212;
    color: #e5e5e5;
    padding: 12px 14px;
    margin: 0;
    border-radius: 8px;
    font-size: 0.78em;
    overflow-x: auto;
  }
  .slide-card :global(.callout) {
    border-left: 4px solid #38bdf8;
    background: rgba(56, 189, 248, 0.09);
    border-radius: 8px;
    padding: 10px 14px;
    margin: 0 0 0.8em;
  }
  .slide-card :global(.callout-tip) { border-left-color: #10b981; background: rgba(16, 185, 129, 0.09); }
  .slide-card :global(.callout-warning) { border-left-color: #f59e0b; background: rgba(245, 158, 11, 0.1); }
  .slide-card :global(.callout-caution) { border-left-color: #ef4444; background: rgba(239, 68, 68, 0.1); }
  .slide-card :global(.callout-title) { margin: 0 0 4px; font-weight: 700; font-size: 0.82em; text-transform: uppercase; }
  .slide-card :global(.heading-anchor) { display: none; }
  .slide-card :global(img) { max-height: 48vh; max-width: 100%; }

  .speaker-notes {
    padding: 10px 24px;
    background: var(--color-surface-elevated);
    border-top: 1px solid var(--color-border);
    font-size: 13px;
  }

  .slide-controls {
    border-top: 1px solid var(--color-border);
    background: var(--color-toolbar-bg);
  }

  .progress-bar {
    height: 3px;
    background: var(--color-border);
  }

  .progress-fill {
    height: 100%;
    background: var(--color-accent);
    transition: width 150ms ease;
  }

  .controls-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 10px 16px;
  }

  .controls-row button {
    padding: 5px 12px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: var(--color-surface);
    color: var(--color-text);
    cursor: pointer;
    font-size: 12.5px;
  }

  .controls-row button.active {
    background: var(--color-accent-subtle);
    border-color: var(--color-accent);
    color: var(--color-accent);
  }

  .controls-row button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }

  .counter {
    font-size: 12.5px;
    font-variant-numeric: tabular-nums;
    color: var(--color-muted);
    min-width: 56px;
    text-align: center;
  }

  .exit-btn {
    margin-left: 12px;
  }

  .empty-slides {
    margin: auto;
    font-size: 16px;
    color: var(--color-muted);
  }
</style>
