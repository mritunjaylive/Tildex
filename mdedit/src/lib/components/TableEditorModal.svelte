<script lang="ts">
  import { fade, fly } from "svelte/transition";

  export type ColAlign = "left" | "center" | "right";

  export interface TableData {
    from: number;
    to: number;
    headers: string[];
    alignments: ColAlign[];
    rows: string[][];
  }

  interface Props {
    visible?: boolean;
    initialTable?: TableData | null;
    onclose?: () => void;
    onapply?: (markdown: string, range: { from: number; to: number } | null) => void;
  }

  let { visible = false, initialTable = null, onclose, onapply }: Props = $props();

  let headers = $state<string[]>(["Column 1", "Column 2", "Column 3"]);
  let alignments = $state<ColAlign[]>(["left", "left", "left"]);
  let rows = $state<string[][]>([
    ["Cell 1", "Cell 2", "Cell 3"],
    ["Cell 4", "Cell 5", "Cell 6"],
  ]);
  let replaceRange = $state<{ from: number; to: number } | null>(null);

  $effect(() => {
    if (!visible) return;
    if (initialTable) {
      headers = [...initialTable.headers];
      alignments = [...initialTable.alignments];
      rows = initialTable.rows.map((r) => [...r]);
      replaceRange = { from: initialTable.from, to: initialTable.to };
    } else {
      headers = ["Column 1", "Column 2", "Column 3"];
      alignments = ["left", "left", "left"];
      rows = [
        ["Cell 1", "Cell 2", "Cell 3"],
        ["Cell 4", "Cell 5", "Cell 6"],
      ];
      replaceRange = null;
    }
  });

  function addRow() {
    rows = [...rows, headers.map(() => "")];
  }

  function removeRow(idx: number) {
    if (rows.length <= 1) return;
    rows = rows.filter((_, i) => i !== idx);
  }

  function addColumn() {
    const idx = headers.length + 1;
    headers = [...headers, `Column ${idx}`];
    alignments = [...alignments, "left"];
    rows = rows.map((r) => [...r, ""]);
  }

  function removeColumn(colIdx: number) {
    if (headers.length <= 1) return;
    headers = headers.filter((_, i) => i !== colIdx);
    alignments = alignments.filter((_, i) => i !== colIdx);
    rows = rows.map((r) => r.filter((_, i) => i !== colIdx));
  }

  function cycleAlign(colIdx: number) {
    const order: ColAlign[] = ["left", "center", "right"];
    const next = order[(order.indexOf(alignments[colIdx]) + 1) % order.length];
    alignments = alignments.map((a, i) => (i === colIdx ? next : a));
  }

  function sortByColumn(colIdx: number, dir: 1 | -1 = 1) {
    rows = [...rows].sort((a, b) => (a[colIdx] ?? "").localeCompare(b[colIdx] ?? "") * dir);
  }

  function toFormattedMarkdown(): string {
    const colCount = headers.length;
    const widths = Array.from({ length: colCount }, (_, c) => {
      let max = Math.max(3, (headers[c] ?? "").trim().length);
      for (const r of rows) {
        max = Math.max(max, (r[c] ?? "").trim().length);
      }
      return max;
    });

    const padCell = (txt: string, w: number, align: ColAlign) => {
      const clean = txt.trim().replace(/\|/g, "\\|");
      if (align === "right") return clean.padStart(w, " ");
      if (align === "center") {
        const diff = Math.max(0, w - clean.length);
        const left = Math.floor(diff / 2);
        return " ".repeat(left) + clean + " ".repeat(diff - left);
      }
      return clean.padEnd(w, " ");
    };

    const headerLine = "| " + headers.map((h, c) => padCell(h, widths[c], alignments[c])).join(" | ") + " |";
    const sepLine =
      "| " +
      alignments
        .map((a, c) => {
          const w = widths[c];
          if (a === "center") return ":" + "-".repeat(Math.max(1, w - 2)) + ":";
          if (a === "right") return "-".repeat(Math.max(2, w - 1)) + ":";
          return "-".repeat(w);
        })
        .join(" | ") +
      " |";
    const bodyLines = rows.map(
      (r) => "| " + headers.map((_, c) => padCell(r[c] ?? "", widths[c], alignments[c])).join(" | ") + " |"
    );

    return [headerLine, sepLine, ...bodyLines].join("\n");
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="tbl-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="tbl-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Visual Table Editor" aria-modal="true">
    <div class="tbl-header">
      <div>
        <h2>Visual Table Editor</h2>
        <p class="tbl-sub">Edit cells, sort columns, toggle alignments, and auto-format GFM Markdown</p>
      </div>
      <div class="tbl-top-btns">
        <button type="button" onclick={addRow}>+ Row</button>
        <button type="button" onclick={addColumn}>+ Column</button>
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
      </div>
    </div>

    <div class="tbl-scroll">
      <table>
        <thead>
          <tr>
            <th class="row-num">#</th>
            {#each headers as h, c (c)}
              <th>
                <div class="th-cell">
                  <input type="text" bind:value={headers[c]} aria-label="Header column {c + 1}" />
                  <div class="col-tools">
                    <button type="button" title="Align: {alignments[c]}" onclick={() => cycleAlign(c)}>
                      {alignments[c] === "left" ? "⬅" : alignments[c] === "center" ? "↔" : "➡"}
                    </button>
                    <button type="button" title="Sort A-Z" onclick={() => sortByColumn(c, 1)}>↑</button>
                    <button type="button" title="Remove column" onclick={() => removeColumn(c)}>×</button>
                  </div>
                </div>
              </th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each rows as row, r (r)}
            <tr>
              <td class="row-num">
                <span>{r + 1}</span>
                <button type="button" title="Delete row" onclick={() => removeRow(r)}>×</button>
              </td>
              {#each headers as _, c (c)}
                <td>
                  <input type="text" bind:value={rows[r][c]} aria-label="Row {r + 1} column {c + 1}" />
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="tbl-footer">
      <button type="button" class="btn-sec" onclick={onclose}>Cancel</button>
      <button
        type="button"
        class="btn-primary"
        onclick={() => {
          onapply?.(toFormattedMarkdown(), replaceRange);
          onclose?.();
        }}
      >
        {replaceRange ? "Update Table in Editor" : "Insert Table"}
      </button>
    </div>
  </div>
{/if}

<style>
  .tbl-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 270; }
  .tbl-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 820px; max-width: 94vw; max-height: 85vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 271; display: flex; flex-direction: column; overflow: hidden;
  }
  .tbl-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .tbl-header h2 { margin: 0; font-size: 15.5px; }
  .tbl-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .tbl-top-btns { display: flex; gap: 6px; align-items: center; }
  .tbl-top-btns button {
    padding: 4px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .tbl-top-btns .close-btn { border: none; background: transparent; font-size: 19px; color: var(--color-muted); }
  .tbl-scroll { flex: 1; overflow: auto; padding: 14px 18px; }
  table { border-collapse: collapse; width: 100%; }
  th, td { border: 1px solid var(--color-border); padding: 4px 6px; vertical-align: top; }
  th { background: var(--color-surface-elevated); }
  .th-cell { display: flex; flex-direction: column; gap: 4px; }
  .col-tools { display: flex; gap: 4px; }
  .col-tools button, .row-num button {
    border: 1px solid var(--color-border); background: var(--color-surface); color: var(--color-muted);
    border-radius: 4px; padding: 1px 5px; font-size: 10.5px; cursor: pointer;
  }
  th input, td input {
    width: 100%; min-width: 100px; border: 1px solid transparent; border-radius: 4px;
    background: transparent; color: var(--color-text); padding: 4px 6px; font-size: 12.5px;
  }
  th input { font-weight: 600; }
  th input:focus, td input:focus { outline: none; border-color: var(--color-accent); background: var(--color-input-bg); }
  .row-num { width: 48px; text-align: center; color: var(--color-muted); font-size: 11px; white-space: nowrap; }
  .tbl-footer {
    display: flex; justify-content: flex-end; gap: 8px;
    padding: 12px 18px; border-top: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .btn-sec {
    padding: 6px 12px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12.5px; cursor: pointer;
  }
  .btn-primary {
    padding: 6px 14px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12.5px; font-weight: 500; cursor: pointer;
  }
</style>
