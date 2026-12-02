<script lang="ts">
  interface HeadingEntry {
    level: number;
    text: string;
    lineNumber: number;
  }

  interface Props {
    content?: string;
    cursorLine?: number;
    onjump?: (detail: { line: number }) => void;
    onreorderSection?: (detail: { fromIndex: number; toIndex: number }) => void;
  }

  let { content = "", cursorLine = 1, onjump, onreorderSection }: Props = $props();
  let draggedIdx = $state<number | null>(null);

  const headings = $derived(parseHeadings(content));

  const activeIdx = $derived.by(() => {
    let best = -1;
    for (let i = 0; i < headings.length; i++) {
      if (headings[i].lineNumber <= cursorLine) best = i;
      else break;
    }
    return best;
  });

  function parseHeadings(src: string): HeadingEntry[] {
    const lines = src.split("\n");
    const result: HeadingEntry[] = [];
    let inCode = false;
    for (let i = 0; i < lines.length; i++) {
      const line = lines[i];
      if (line.trim().startsWith("```") || line.trim().startsWith("~~~")) {
        inCode = !inCode;
        continue;
      }
      if (inCode) continue;
      const m = line.match(/^(#{1,6})\s+(.+)/);
      if (m) {
        result.push({ level: m[1].length, text: m[2].replace(/\s+#+\s*$/, "").trim(), lineNumber: i + 1 });
      }
    }
    return result;
  }
</script>

<div class="outline" aria-label="Document outline">
  <div class="outline-header">Outline</div>
  {#if headings.length === 0}
    <p class="outline-empty">No headings</p>
  {:else}
    <ul class="outline-list">
      {#each headings as h, i (h.lineNumber)}
        <li
          style="padding-left: {(h.level - 1) * 12 + 8}px"
          draggable={true}
          ondragstart={() => { draggedIdx = i; }}
          ondragover={(e) => { e.preventDefault(); }}
          ondrop={(e) => {
            e.preventDefault();
            if (draggedIdx !== null && draggedIdx !== i) {
              onreorderSection?.({ fromIndex: draggedIdx, toIndex: i });
            }
            draggedIdx = null;
          }}
        >
          <button
            class:active={i === activeIdx}
            onclick={() => onjump?.({ line: h.lineNumber })}
            title="Go to line {h.lineNumber} (drag to reorder section)"
          >
            {h.text}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .outline {
    display: flex;
    flex-direction: column;
    background: var(--color-sidebar-bg);
    border-left: 1px solid var(--color-border);
    width: 210px;
    min-width: 180px;
    max-width: 260px;
    overflow: hidden;
    flex-shrink: 0;
  }

  .outline-header {
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-sidebar-header);
    border-bottom: 1px solid var(--color-border);
    user-select: none;
  }

  .outline-empty {
    padding: 14px;
    font-size: 12px;
    color: var(--color-muted);
    text-align: center;
  }

  .outline-list {
    list-style: none;
    margin: 0;
    padding: 6px 4px;
    overflow-y: auto;
    flex: 1;
  }

  .outline-list li {
    margin: 1px 0;
  }

  .outline-list button {
    display: block;
    width: 100%;
    text-align: left;
    background: none;
    border: none;
    border-left: 2px solid transparent;
    border-radius: 0 5px 5px 0;
    cursor: pointer;
    padding: 4px 8px 4px 8px;
    font-size: 12.5px;
    color: var(--color-sidebar-text);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: background 0.1s, color 0.1s;
  }

  .outline-list button:hover {
    color: var(--color-text);
    background: var(--color-sidebar-hover);
  }

  .outline-list button.active {
    color: var(--color-accent);
    border-left-color: var(--color-accent);
    font-weight: 600;
    background: var(--color-accent-subtle);
  }
</style>
