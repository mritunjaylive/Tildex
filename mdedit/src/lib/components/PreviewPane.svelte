<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { renderFull, renderIncremental, setDarkMode } from "../preview/renderer";
  import { getSourceLineFromClick } from "../preview/scrollsync";

  interface Props {
    docId: string;
    content: string;
    previewStyle?: "github" | "serif";
    previewWidth?: "full" | "centered";
    customCss?: string;
    isDark?: boolean;
    onjumpToLine?: (detail: { line: number }) => void;
    containerEl?: HTMLElement | undefined;
  }

  let {
    docId,
    content,
    previewStyle = "github",
    previewWidth = "full",
    customCss = "",
    isDark = false,
    onjumpToLine,
    containerEl = $bindable(),
  }: Props = $props();

  let container: HTMLElement;
  let styleEl: HTMLStyleElement | null = null;
  let version = 0;
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  const DEBOUNCE_MS = 30;
  let initializedDocId = "";

  async function doFullRender() {
    if (!container) return;
    version++;
    setDarkMode(isDark);
    await renderFull(docId, content, version, container);
    initializedDocId = docId;
  }

  async function doIncrementalRender() {
    if (!container) return;
    version++;
    setDarkMode(isDark);
    await renderIncremental(docId, content, version, container);
  }

  function scheduleRender() {
    if (debounceTimer !== null) clearTimeout(debounceTimer);
    if (docId !== initializedDocId) {
      doFullRender();
      return;
    }
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      doIncrementalRender();
    }, DEBOUNCE_MS);
  }

  function handleClick(e: MouseEvent) {
    const line = getSourceLineFromClick(e);
    if (line !== null) onjumpToLine?.({ line });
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
    scheduleRender();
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
  class:centered={previewWidth === "centered"}
  class:dark={isDark}
  aria-label="Preview"
  role="region"
  bind:this={containerEl}
>
  {#if frontMatter}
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

  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div
    class="preview-content"
    bind:this={container}
    onclick={handleClick}
  ></div>
</div>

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

  .centered .preview-content {
    max-width: 780px;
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
    text-align: left;
    padding: 2px 10px 2px 0;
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
  .preview-content :global(.code-block) {
    background: #121212 !important;
    color: #e5e5e5;
    border: 1px solid var(--color-border);
  }

  /* Strikethrough */
  .preview-content :global(del) { text-decoration: line-through; color: var(--color-muted, #888); }

  /* Task list */
  .preview-content :global(.task-list-item) { list-style: none; }
  .preview-content :global(.task-list-item input) { margin-left: -1.5em; margin-right: 0.4em; }
</style>
