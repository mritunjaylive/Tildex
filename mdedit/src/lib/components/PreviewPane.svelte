<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { renderFull, renderIncremental, setDarkMode } from "../preview/renderer";
  import { getSourceLineFromClick } from "../preview/scrollsync";
  import type { PreviewStyle } from "../stores/settings";
  import { workspaceIndex } from "../stores/workspaceIndex";
  import ImageLightbox from "./ImageLightbox.svelte";
  import ContextMenu, { type ContextMenuItem } from "./ContextMenu.svelte";

  interface Props {
    docId: string;
    content: string;
    filePath?: string | null;
    previewStyle?: PreviewStyle;
    previewWidth?: "full" | "centered";
    customCss?: string;
    isDark?: boolean;
    isPlainText?: boolean;
    onjumpToLine?: (detail: { line: number }) => void;
    ontoggleTask?: (detail: { lineStart: number; lineEnd: number; indexInBlock: number; checked: boolean }) => void;
    onopenWikiLink?: (detail: { target: string }) => void;
    onscrollProgress?: (pct: number) => void;
    onpreviewScroll?: (el: HTMLElement) => void;
    oneditPlainText?: () => void;
    oncopyHtml?: () => void;
    onprintPdf?: () => void;
    containerEl?: HTMLElement | undefined;
  }

  let {
    docId,
    content,
    filePath = null,
    previewStyle = "github",
    previewWidth = "full",
    customCss = "",
    isDark = false,
    isPlainText = false,
    onjumpToLine,
    ontoggleTask,
    onopenWikiLink,
    onscrollProgress,
    onpreviewScroll,
    oneditPlainText,
    oncopyHtml,
    onprintPdf,
    containerEl = $bindable(),
  }: Props = $props();

  let previewTxtAsMarkdown = $state(false);

  let lightboxSrc = $state<string | null>(null);
  let lightboxAlt = $state("");
  let hoverCard = $state<{ x: number; y: number; title: string; snippet: string } | null>(null);
  let previewCtx = $state<{ x: number; y: number; selectedText: string; line: number | null } | null>(null);

  function openPreviewContextMenu(e: MouseEvent) {
    e.preventDefault();
    e.stopPropagation();
    const selectedText = window.getSelection()?.toString() ?? "";
    const line = getSourceLineFromClick(e);
    previewCtx = { x: e.clientX, y: e.clientY, selectedText, line };
  }

  const previewCtxItems = $derived.by((): ContextMenuItem[] => {
    const sel = previewCtx?.selectedText ?? "";
    const line = previewCtx?.line ?? null;
    return [
      {
        id: "copy-sel",
        label: "Copy Selection",
        shortcut: "Ctrl+C",
        icon: "copy",
        disabled: sel.length === 0,
        action: () => { if (sel) navigator.clipboard?.writeText(sel).catch(() => {}); },
      },
      {
        id: "copy-html",
        label: "Copy Rendered HTML",
        icon: "code",
        action: () => { oncopyHtml?.(); },
      },
      {
        id: "jump-line",
        label: line !== null ? `Jump to Source Line (${line + 1})` : "Jump to Source Line",
        icon: "jump",
        disabled: line === null,
        action: () => { if (line !== null) onjumpToLine?.({ line }); },
      },
      { divider: true },
      {
        id: "print-pdf",
        label: "Print / Export PDF…",
        icon: "print",
        action: () => { onprintPdf?.(); },
      },
    ];
  });

  let container: HTMLElement;
  let styleEl: HTMLStyleElement | null = null;
  let version = 0;
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  const BASE_DEBOUNCE_MS = 140;
  const LARGE_DOC_DEBOUNCE_MS = 250;
  let initializedDocId = "";

  async function doFullRender() {
    if (!container) return;
    version++;
    setDarkMode(isDark);
    await renderFull(docId, content, version, container, filePath);
    initializedDocId = docId;
  }

  async function doIncrementalRender() {
    if (!container) return;
    version++;
    setDarkMode(isDark);
    await renderIncremental(docId, content, version, container, filePath);
  }

  function scheduleRender() {
    if (debounceTimer !== null) clearTimeout(debounceTimer);
    if (isPlainText && !previewTxtAsMarkdown) return;
    if (docId !== initializedDocId) {
      doFullRender();
      return;
    }
    const delay = content.length > 50_000 ? LARGE_DOC_DEBOUNCE_MS : BASE_DEBOUNCE_MS;
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      doIncrementalRender();
    }, delay);
  }

  function handleClick(e: MouseEvent) {
    const target = e.target as HTMLElement;

    // Interactive task-list checkbox write-back
    if (target instanceof HTMLInputElement && target.type === "checkbox" && target.dataset.taskIndex !== undefined) {
      e.stopPropagation();
      const section = target.closest<HTMLElement>("[data-block-index]");
      if (!section) return;
      const lineStart = parseInt(section.dataset.lineStart ?? "-1", 10);
      const lineEnd = parseInt(section.dataset.lineEnd ?? "-1", 10);
      const indexInBlock = parseInt(target.dataset.taskIndex, 10);
      if (lineStart >= 0 && lineEnd >= lineStart) {
        ontoggleTask?.({ lineStart, lineEnd, indexInBlock, checked: target.checked });
      }
      return;
    }

    // Wiki-links: [[Target]]
    const wikiEl = target.closest<HTMLAnchorElement>("a.wiki-link[data-wikilink]");
    if (wikiEl) {
      e.preventDefault();
      e.stopPropagation();
      const wikiTarget = wikiEl.dataset.wikilink;
      if (wikiTarget) onopenWikiLink?.({ target: wikiTarget });
      return;
    }

    // Smooth scroll for in-page heading anchors & TOC links
    const anchorEl = target.closest<HTMLAnchorElement>('a[href^="#"]');
    if (anchorEl) {
      e.preventDefault();
      e.stopPropagation();
      const rawHash = anchorEl.getAttribute("href")?.slice(1) ?? "";
      if (rawHash && container) {
        const decoded = decodeURIComponent(rawHash);
        const targetHeading = container.querySelector<HTMLElement>(`[id="${CSS.escape(decoded)}"]`);
        targetHeading?.scrollIntoView({ behavior: "smooth", block: "start" });
      }
      if (anchorEl.classList.contains("heading-anchor")) {
        const line = getSourceLineFromClick(e);
        if (line !== null) onjumpToLine?.({ line });
      }
      return;
    }

    // Open Image Lightbox on image click
    if (target instanceof HTMLImageElement && target.src) {
      e.stopPropagation();
      lightboxSrc = target.src;
      lightboxAlt = target.alt || target.title || "";
      return;
    }

    // Ignore clicks on code copy header or TOC container
    if (target.closest(".code-block-header") || target.closest(".markdown-toc")) return;

    const line = getSourceLineFromClick(e);
    if (line !== null) onjumpToLine?.({ line });
  }

  function handleMouseOver(e: MouseEvent) {
    const target = e.target as HTMLElement;
    const wikiEl = target.closest<HTMLAnchorElement>("a.wiki-link[data-wikilink]");
    if (wikiEl) {
      const targetName = wikiEl.dataset.wikilink ?? "";
      const norm = targetName.replace(/\.(md|markdown|mdown)$/i, "").trim().toLowerCase();
      const note = $workspaceIndex.notes.find((n) => n.name.toLowerCase() === norm);
      const rect = wikiEl.getBoundingClientRect();
      hoverCard = {
        x: Math.min(window.innerWidth - 290, Math.max(12, rect.left)),
        y: rect.bottom + 6,
        title: note ? note.name : `[[${targetName}]]`,
        snippet: note
          ? `${note.relative_path}${note.tags.length ? " · " + note.tags.map((t) => "#" + t).join(" ") : ""}`
          : "Click to create or locate this note",
      };
      return;
    }

    const anchorEl = target.closest<HTMLAnchorElement>('a[href^="#"]');
    if (anchorEl && !anchorEl.classList.contains("heading-anchor") && container) {
      const hash = decodeURIComponent(anchorEl.getAttribute("href")?.slice(1) ?? "");
      const heading = hash ? container.querySelector<HTMLElement>(`[id="${CSS.escape(hash)}"]`) : null;
      if (heading) {
        const rect = anchorEl.getBoundingClientRect();
        const nextEl = heading.nextElementSibling;
        hoverCard = {
          x: Math.min(window.innerWidth - 290, Math.max(12, rect.left)),
          y: rect.bottom + 6,
          title: (heading.textContent ?? "").replace(/#$/, "").trim(),
          snippet: (nextEl?.textContent ?? "Jump to section").slice(0, 140),
        };
        return;
      }
    }
    hoverCard = null;
  }

  function handleScroll(e: Event) {
    const el = e.currentTarget as HTMLElement;
    onpreviewScroll?.(el);
    const max = el.scrollHeight - el.clientHeight;
    onscrollProgress?.(max > 0 ? Math.min(100, Math.max(0, (el.scrollTop / max) * 100)) : 0);
  }

  onMount(() => {
    // Inject custom CSS style element
    styleEl = document.createElement("style");
    styleEl.id = "tildex-custom-css";
    document.head.appendChild(styleEl);
    doFullRender();
  });

  onDestroy(() => {
    if (debounceTimer !== null) clearTimeout(debounceTimer);
    styleEl?.remove();
  });

  $effect(() => {
    // Update custom CSS
    if (styleEl) styleEl.textContent = customCss;
  });

  $effect(() => {
    const _c = content;
    const _d = docId;
    const _dark = isDark;
    const _pt = isPlainText;
    const _md = previewTxtAsMarkdown;
    if (!_pt || _md) {
      scheduleRender();
    }
  });

  $effect(() => {
    const _d = docId;
    previewTxtAsMarkdown = false;
  });

  // Parse YAML front matter for display
  const frontMatter = $derived(parseFrontMatter(content));

  function parseFrontMatter(src: string): Record<string, string> | null {
    if (!src.startsWith("---")) return null;
    const end = src.indexOf("\n---", 3);
    if (end < 0) return null;
    const yaml = src.slice(4, end).trim();
    const result: Record<string, string> = {};
    for (const line of yaml.split("\n")) {
      const m = line.match(/^(\w+):\s*(.+)/);
      if (m) result[m[1]] = m[2].trim();
    }
    return Object.keys(result).length > 0 ? result : null;
  }
</script>

<div
  class="preview-pane"
  class:github={previewStyle === "github"}
  class:serif={previewStyle === "serif"}
  class:academic={previewStyle === "academic"}
  class:notion={previewStyle === "notion"}
  class:newspaper={previewStyle === "newspaper"}
  class:minimal={previewStyle === "minimal"}
  class:centered={previewWidth === "centered"}
  class:dark={isDark}
  aria-label="Preview"
  role="region"
  bind:this={containerEl}
  onscroll={handleScroll}
  oncontextmenu={openPreviewContextMenu}
>
  <div class="print-page-spacer-top" aria-hidden="true">
    <div class="print-spacer-row"><div class="print-spacer-cell">&nbsp;</div></div>
  </div>
  <div class="print-page-body">
    <div class="print-body-row">
      <div class="print-body-cell">
        {#if isPlainText}
          <div class="txt-banner" role="region" aria-label="Plain text document notice">
            <span>Plain Text (<code>.txt</code>) detected</span>
            <div class="txt-banner-actions">
              {#if oneditPlainText}
                <button type="button" class="txt-btn primary" onclick={oneditPlainText}>Edit File</button>
              {/if}
              <button
                type="button"
                class="txt-btn"
                onclick={() => {
                  previewTxtAsMarkdown = !previewTxtAsMarkdown;
                  if (previewTxtAsMarkdown) {
                    initializedDocId = "";
                    scheduleRender();
                  }
                }}
              >
                {previewTxtAsMarkdown ? "View as Plain Text" : "Preview as Markdown"}
              </button>
            </div>
          </div>
        {/if}

        {#if frontMatter && (!isPlainText || previewTxtAsMarkdown)}
          <div class="front-matter" aria-label="Document metadata">
            <table>
              <tbody>
                {#each Object.entries(frontMatter) as [key, value]}
                  <tr>
                    <th>{key}</th>
                    <td>{value}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}

        {#if isPlainText && !previewTxtAsMarkdown}
          <pre class="plain-text-preview">{content}</pre>
        {/if}

        <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions a11y_mouse_events_have_key_events -->
        <div
          class="preview-content"
          hidden={isPlainText && !previewTxtAsMarkdown}
          bind:this={container}
          onclick={handleClick}
          onmouseover={handleMouseOver}
          onmouseout={() => { hoverCard = null; }}
        ></div>
      </div>
    </div>
  </div>
  <div class="print-page-spacer-bottom" aria-hidden="true">
    <div class="print-spacer-row"><div class="print-spacer-cell">&nbsp;</div></div>
  </div>
</div>

{#if hoverCard}
  <div class="link-preview-card" style="left: {hoverCard.x}px; top: {hoverCard.y}px;" role="tooltip">
    <div class="lpc-title">{hoverCard.title}</div>
    <div class="lpc-snippet">{hoverCard.snippet}</div>
  </div>
{/if}

<ImageLightbox
  src={lightboxSrc}
  alt={lightboxAlt}
  onclose={() => { lightboxSrc = null; }}
/>

<ContextMenu
  visible={previewCtx !== null}
  x={previewCtx?.x ?? 0}
  y={previewCtx?.y ?? 0}
  items={previewCtxItems}
  onclose={() => { previewCtx = null; }}
/>

<style>
  .preview-pane {
    flex: 1;
    overflow-y: auto;
    background: var(--color-preview-bg, #fff);
    color: var(--color-preview-text, #24292e);
    display: flex;
    flex-direction: column;
  }

  .preview-content {
    flex: 1;
    padding: 24px 36px 56px;
    font-family: var(--font-ui);
    font-size: 15.5px;
    line-height: 1.7;
    min-height: 0;
  }

  .serif .preview-content {
    font-family: Georgia, "Times New Roman", Times, serif;
    max-width: 720px;
    width: 100%;
    margin: 0 auto;
  }

  .academic .preview-content {
    font-family: "Times New Roman", Georgia, serif;
    max-width: 700px;
    width: 100%;
    margin: 0 auto;
    line-height: 1.85;
    text-align: justify;
  }

  .notion .preview-content {
    font-family: var(--font-ui);
    max-width: 760px;
    width: 100%;
    margin: 0 auto;
    font-size: 16px;
    line-height: 1.72;
  }

  .notion .preview-content :global(h1),
  .notion .preview-content :global(h2),
  .notion .preview-content :global(h3) {
    border-bottom: none;
  }

  .newspaper .preview-content {
    font-family: Georgia, "Times New Roman", serif;
    column-count: 2;
    column-gap: 32px;
    font-size: 14.5px;
    line-height: 1.65;
  }

  .minimal .preview-content {
    font-family: var(--font-ui);
    max-width: 680px;
    width: 100%;
    margin: 0 auto;
    font-size: 15px;
  }

  .minimal .preview-content :global(h1),
  .minimal .preview-content :global(h2),
  .minimal .preview-content :global(h3) {
    border-bottom: none;
    font-weight: 500;
  }

  .preview-content :global(img) {
    cursor: zoom-in;
    border-radius: 6px;
  }

  .preview-content :global(mark) {
    background: var(--color-mark-bg);
    color: var(--color-mark-text);
    padding: 0.08em 0.28em;
    border-radius: 3px;
  }

  .preview-content :global(abbr) {
    text-decoration: underline dotted var(--color-accent);
    cursor: help;
  }

  .preview-content :global(details) {
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 8px 14px;
    margin-bottom: 14px;
    background: var(--color-surface);
  }

  .preview-content :global(summary) {
    cursor: pointer;
    font-weight: 600;
    user-select: none;
  }

  .preview-content :global(dl) {
    margin: 0 0 16px;
  }

  .preview-content :global(dt) {
    font-weight: 700;
    margin-top: 10px;
  }

  .preview-content :global(dd) {
    margin-left: 20px;
    color: var(--color-text-secondary);
  }

  .preview-content :global(.embed-media) {
    margin: 16px 0;
  }

  .preview-content :global(.embed-media video),
  .preview-content :global(.embed-media audio),
  .preview-content :global(.embed-pdf) {
    max-width: 100%;
    border-radius: 8px;
    border: 1px solid var(--color-border);
  }

  .preview-content :global(.embed-media figcaption) {
    margin-top: 6px;
    font-size: 12px;
    color: var(--color-muted);
    text-align: center;
  }

  .link-preview-card {
    position: fixed;
    z-index: 420;
    width: 270px;
    padding: 9px 12px;
    border-radius: 8px;
    border: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
    color: var(--color-text);
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.32);
    pointer-events: none;
  }

  .lpc-title {
    font-size: 12.5px;
    font-weight: 600;
    margin-bottom: 3px;
  }

  .lpc-snippet {
    font-size: 11.5px;
    color: var(--color-muted);
    line-height: 1.4;
  }

  .centered .preview-content {
    max-width: 72ch;
    width: 100%;
    margin: 0 auto;
  }

  /* Front matter box */
  .front-matter {
    margin: 16px 32px 0;
    padding: 10px 14px;
    border: 1px solid var(--color-border, #ddd);
    border-radius: 6px;
    background: var(--color-th-bg, #f6f8fa);
    font-size: 12px;
  }

  .front-matter table { border-collapse: collapse; width: 100%; }
  .front-matter th {
    width: 1%;
    text-align: left;
    padding: 3px 18px 3px 0;
    color: var(--color-muted, #888);
    font-weight: 500;
    white-space: nowrap;
  }
  .front-matter td { color: var(--color-preview-text, #333); }

  /* ── Markdown styles ── */
  .preview-content :global(h1),
  .preview-content :global(h2),
  .preview-content :global(h3),
  .preview-content :global(h4),
  .preview-content :global(h5),
  .preview-content :global(h6) {
    margin-top: 24px;
    margin-bottom: 16px;
    font-weight: 600;
    line-height: 1.25;
    border-bottom: 1px solid var(--color-border, #eaecef);
    padding-bottom: 0.3em;
  }
  .preview-content :global(h1) { font-size: 2em; }
  .preview-content :global(h2) { font-size: 1.5em; }
  .preview-content :global(h3) { font-size: 1.25em; }
  .preview-content :global(p) { margin-top: 0; margin-bottom: 16px; }
  .preview-content :global(a) { color: var(--color-link, #0366d6); text-decoration: none; }
  .preview-content :global(a:hover) { text-decoration: underline; }
  .preview-content :global(a.wiki-link) {
    color: var(--color-accent);
    background: var(--color-accent-subtle);
    padding: 0.05em 0.3em;
    border-radius: 4px;
    font-weight: 500;
  }
  .preview-content :global(a.wiki-link:hover) {
    text-decoration: underline;
  }
  .preview-content :global(code) {
    font-family: var(--font-mono);
    font-size: 86%;
    background: var(--color-code-bg);
    border-radius: 4px;
    padding: 0.18em 0.42em;
  }
  .preview-content :global(pre) {
    background: var(--color-pre-bg, #f6f8fa);
    border-radius: 6px;
    font-size: 85%;
    line-height: 1.45;
    overflow: auto;
    padding: 16px;
    margin-bottom: 16px;
  }
  .preview-content :global(pre code) { background: transparent; padding: 0; font-size: 100%; }
  .preview-content :global(blockquote) {
    border-left: 4px solid var(--color-quote-border, #dfe2e5);
    color: var(--color-muted, #6a737d);
    margin: 0 0 16px 0;
    padding: 0 1em;
  }
  .preview-content :global(table) { border-collapse: collapse; width: 100%; margin-bottom: 16px; }
  .preview-content :global(th), .preview-content :global(td) {
    border: 1px solid var(--color-table-border, #dfe2e5);
    padding: 6px 13px;
  }
  .preview-content :global(th) { background: var(--color-th-bg, #f6f8fa); font-weight: 600; }
  .preview-content :global(tr:nth-child(even)) { background: var(--color-tr-even, #f6f8fa); }
  .preview-content :global(img) { max-width: 100%; }
  .preview-content :global(ul), .preview-content :global(ol) { margin-bottom: 16px; padding-left: 2em; }
  .preview-content :global(li) { margin-top: 0.25em; }
  .preview-content :global(hr) { border: 0; border-top: 1px solid var(--color-border, #eaecef); margin: 24px 0; }
  .preview-content :global(input[type="checkbox"]) { margin-right: 0.5em; }

  /* Footnotes */
  .preview-content :global(.footnote-definition) { font-size: 85%; color: var(--color-muted, #888); border-top: 1px solid var(--color-border, #eee); margin-top: 24px; padding-top: 8px; }

  /* Section wrappers transparent */
  .preview-content :global(section) { display: contents; }

  /* Math */
  .preview-content :global(.math-block) { overflow-x: auto; margin: 16px 0; text-align: center; }
  .preview-content :global(.math-inline) { font-style: italic; }

  /* Mermaid */
  .preview-content :global(.mermaid-diagram) { margin: 16px 0; text-align: center; overflow-x: auto; }
  .preview-content :global(.mermaid-diagram svg) { max-width: 100%; }
  .preview-content :global(.mermaid-error) { color: var(--color-danger); background: var(--color-danger-bg); padding: 10px 12px; border-radius: 6px; font-size: 85%; }

  /* Syntax highlighting (syntect uses base16-ocean.dark tokens) */
  .preview-content :global(.code-block-wrapper) {
    margin-bottom: 16px;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid var(--color-border);
    background: #121212;
  }
  .preview-content :global(.code-block-header) {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 5px 12px;
    background: #1a1a1a;
    border-bottom: 1px solid #262626;
    font-family: var(--font-mono);
    font-size: 11px;
    color: #a3a3a3;
    user-select: none;
  }
  .preview-content :global(.code-lang) {
    text-transform: lowercase;
    letter-spacing: 0.03em;
  }
  .preview-content :global(.code-copy-btn) {
    background: transparent;
    border: 1px solid #333333;
    border-radius: 4px;
    color: #d4d4d4;
    font-size: 11px;
    padding: 2px 8px;
    cursor: pointer;
    transition: background 0.12s, color 0.12s, border-color 0.12s;
  }
  .preview-content :global(.code-copy-btn:hover) {
    background: #262626;
    color: #ffffff;
  }
  .preview-content :global(.code-copy-btn.copied) {
    border-color: var(--color-success);
    color: var(--color-success);
  }
  .preview-content :global(.code-block-wrapper pre) {
    margin: 0;
    border-radius: 0;
    border: none;
  }
  .preview-content :global(.code-block) {
    background: #121212;
    color: #e5e5e5;
  }
  .preview-content :global(input[type="checkbox"]) {
    cursor: pointer;
    accent-color: var(--color-accent);
  }

  /* Strikethrough */
  .preview-content :global(del) { text-decoration: line-through; color: var(--color-muted, #888); }

  /* Task list */
  .preview-content :global(ul.contains-task-list),
  .preview-content :global(ol.contains-task-list) {
    padding-left: 0.45em;
  }
  .preview-content :global(.task-list-item),
  .preview-content :global(li:has(> input[type="checkbox"])) {
    list-style: none !important;
  }
  .preview-content :global(.task-list-item input),
  .preview-content :global(li > input[type="checkbox"]) {
    margin-left: 0;
    margin-right: 0.5em;
  }

  /* Heading anchors */
  .preview-content :global(.heading-anchor) {
    margin-left: 0.4em;
    opacity: 0;
    color: var(--color-muted);
    font-weight: 400;
    text-decoration: none;
    transition: opacity 0.12s ease, color 0.12s ease;
  }
  .preview-content :global(h1:hover .heading-anchor),
  .preview-content :global(h2:hover .heading-anchor),
  .preview-content :global(h3:hover .heading-anchor),
  .preview-content :global(h4:hover .heading-anchor),
  .preview-content :global(h5:hover .heading-anchor),
  .preview-content :global(h6:hover .heading-anchor),
  .preview-content :global(.heading-anchor:focus-visible) {
    opacity: 0.85;
  }
  .preview-content :global(.heading-anchor:hover) {
    color: var(--color-accent);
    text-decoration: none;
  }

  /* Callouts / Admonitions */
  .preview-content :global(.callout) {
    border-left: 4px solid #0969da;
    background: rgba(9, 105, 218, 0.08);
    border-radius: 8px;
    padding: 12px 16px;
    margin: 0 0 16px;
  }
  .preview-content :global(.callout-note) {
    border-left-color: #38bdf8;
    background: rgba(56, 189, 248, 0.09);
  }
  .preview-content :global(.callout-tip) {
    border-left-color: #10b981;
    background: rgba(16, 185, 129, 0.09);
  }
  .preview-content :global(.callout-important) {
    border-left-color: #a855f7;
    background: rgba(168, 85, 247, 0.09);
  }
  .preview-content :global(.callout-warning) {
    border-left-color: #f59e0b;
    background: rgba(245, 158, 11, 0.1);
  }
  .preview-content :global(.callout-caution) {
    border-left-color: #ef4444;
    background: rgba(239, 68, 68, 0.1);
  }
  .preview-content :global(.callout-title) {
    margin: 0 0 6px;
    font-weight: 700;
    font-size: 0.88em;
    letter-spacing: 0.02em;
    text-transform: uppercase;
  }
  .preview-content :global(.callout-note .callout-title) { color: #0284c7; }
  .preview-content :global(.callout-tip .callout-title) { color: #059669; }
  .preview-content :global(.callout-important .callout-title) { color: #7e22ce; }
  .preview-content :global(.callout-warning .callout-title) { color: #b45309; }
  .preview-content :global(.callout-caution .callout-title) { color: #dc2626; }
  .dark .preview-content :global(.callout-note .callout-title) { color: #38bdf8; }
  .dark .preview-content :global(.callout-tip .callout-title) { color: #34d399; }
  .dark .preview-content :global(.callout-important .callout-title) { color: #c084fc; }
  .dark .preview-content :global(.callout-warning .callout-title) { color: #fbbf24; }
  .dark .preview-content :global(.callout-caution .callout-title) { color: #f87171; }
  .preview-content :global(.callout > :last-child) { margin-bottom: 0; }

  /* Automatic Table of Contents */
  .preview-content :global(.markdown-toc) {
    background: var(--color-th-bg, #f6f8fa);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 12px 16px;
    margin: 0 0 18px;
  }
  .preview-content :global(.toc-title) {
    font-size: 12px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--color-muted);
    margin-bottom: 8px;
  }
  .preview-content :global(.toc-empty) {
    font-size: 12.5px;
    color: var(--color-muted);
  }
  .preview-content :global(.toc-list) {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .preview-content :global(.toc-list li) {
    margin: 3px 0;
    font-size: 13.5px;
  }
  .preview-content :global(.toc-level-2) { padding-left: 14px; }
  .preview-content :global(.toc-level-3) { padding-left: 28px; }
  .preview-content :global(.toc-level-4) { padding-left: 42px; }
  .preview-content :global(.toc-level-5),
  .preview-content :global(.toc-level-6) { padding-left: 54px; }

  .print-page-spacer-top,
  .print-page-spacer-bottom {
    display: none;
  }

  .print-page-body {
    display: flex;
    flex-direction: column;
    flex: 1;
  }

  .print-body-row,
  .print-body-cell {
    display: contents;
  }

  @media print {
    .preview-pane {
      overflow: visible !important;
      height: auto !important;
    }
    .front-matter,
    .preview-content :global(.mermaid-diagram),
    .preview-content :global(.markdown-toc),
    .preview-content :global(.math-block) {
      break-inside: avoid;
      page-break-inside: avoid;
    }
    .preview-content :global(.heading-anchor),
    .preview-content :global(.code-copy-btn),
    .txt-banner {
      display: none !important;
    }
  }

  .txt-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    margin: 14px 24px 0;
    padding: 8px 12px;
    border-radius: 7px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    font-size: 12px;
    color: var(--color-text-secondary);
  }
  .txt-banner-actions {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .txt-btn {
    padding: 4px 10px;
    border-radius: 5px;
    border: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
    color: var(--color-text);
    font-size: 11.5px;
    font-weight: 500;
    cursor: pointer;
  }
  .txt-btn:hover {
    border-color: var(--color-accent);
    color: var(--color-accent);
  }
  .txt-btn.primary {
    background: var(--color-accent);
    color: #fff;
    border-color: transparent;
  }
  .plain-text-preview {
    margin: 14px 24px 24px;
    padding: 16px 20px;
    white-space: pre-wrap;
    word-break: break-word;
    font-family: var(--font-mono);
    font-size: 13.5px;
    line-height: 1.65;
    color: var(--color-preview-text);
    background: transparent;
    border: none;
  }
</style>
