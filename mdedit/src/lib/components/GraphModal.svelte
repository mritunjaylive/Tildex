<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { workspaceIndex, type NoteIndexEntry } from "../stores/workspaceIndex";

  interface Props {
    visible?: boolean;
    activeFilePath?: string | null;
    onclose?: () => void;
    onopenFile?: (path: string) => void;
  }

  let { visible = false, activeFilePath = null, onclose, onopenFile }: Props = $props();
  let filterQuery = $state("");
  let hoveredPath = $state<string | null>(null);
  let zoom = $state(1);

  interface GraphNode {
    note: NoteIndexEntry;
    x: number;
    y: number;
    degree: number;
  }

  interface GraphEdge {
    from: GraphNode;
    to: GraphNode;
  }

  const graph = $derived.by(() => {
    const notes = $workspaceIndex.notes.slice(0, 120);
    const byName = new Map<string, NoteIndexEntry>();
    for (const n of notes) byName.set(n.name.toLowerCase(), n);

    const degreeMap = new Map<string, number>();
    const rawEdges: [NoteIndexEntry, NoteIndexEntry][] = [];
    for (const src of notes) {
      for (const link of src.wiki_links) {
        const clean = link.target.replace(/\.(md|markdown|mdown)$/i, "").trim().toLowerCase();
        const dst = byName.get(clean);
        if (dst && dst.path !== src.path) {
          rawEdges.push([src, dst]);
          degreeMap.set(src.path, (degreeMap.get(src.path) ?? 0) + 1);
          degreeMap.set(dst.path, (degreeMap.get(dst.path) ?? 0) + 1);
        }
      }
    }

    const cx = 400;
    const cy = 260;
    const nCount = Math.max(1, notes.length);
    const nodes: GraphNode[] = notes.map((note, idx) => {
      const deg = degreeMap.get(note.path) ?? 0;
      const ringRadius = deg > 0 ? 155 + (idx % 3) * 32 : 225;
      const angle = (idx / nCount) * Math.PI * 2;
      return {
        note,
        x: cx + Math.cos(angle) * ringRadius,
        y: cy + Math.sin(angle) * ringRadius,
        degree: deg,
      };
    });

    const nodeByPath = new Map<string, GraphNode>(nodes.map((nd) => [nd.note.path, nd]));
    // Lightweight spring pulls along edges
    for (let step = 0; step < 12; step++) {
      for (const [src, dst] of rawEdges) {
        const a = nodeByPath.get(src.path);
        const b = nodeByPath.get(dst.path);
        if (!a || !b) continue;
        const dx = b.x - a.x;
        const dy = b.y - a.y;
        const dist = Math.hypot(dx, dy) || 1;
        if (dist > 110) {
          a.x += (dx / dist) * 3;
          a.y += (dy / dist) * 3;
          b.x -= (dx / dist) * 3;
          b.y -= (dy / dist) * 3;
        }
      }
    }

    const edges: GraphEdge[] = rawEdges
      .map(([s, d]) => ({ from: nodeByPath.get(s.path)!, to: nodeByPath.get(d.path)! }))
      .filter((e) => e.from && e.to);

    return { nodes, edges };
  });

  function isMatch(node: GraphNode): boolean {
    if (!filterQuery.trim()) return true;
    return node.note.name.toLowerCase().includes(filterQuery.trim().toLowerCase());
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="gr-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="gr-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Knowledge Graph" aria-modal="true">
    <div class="gr-header">
      <div class="gr-left">
        <h2>Knowledge Graph</h2>
        <span class="gr-meta">{graph.nodes.length} notes · {graph.edges.length} connections</span>
      </div>
      <div class="gr-controls">
        <input type="text" placeholder="Filter notes…" bind:value={filterQuery} aria-label="Filter graph nodes" />
        <input type="range" min="0.6" max="2" step="0.1" bind:value={zoom} aria-label="Graph zoom" />
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
      </div>
    </div>

    <div class="gr-canvas">
      {#if graph.nodes.length === 0}
        <p class="empty">Open a workspace folder with Markdown notes and use <code>[[wiki-links]]</code> to visualize connections.</p>
      {:else}
        <svg viewBox="0 0 800 520" style="transform: scale({zoom}); transform-origin: center;">
          {#each graph.edges as edge, i (i)}
            {@const highlighted = hoveredPath === edge.from.note.path || hoveredPath === edge.to.note.path}
            <line
              x1={edge.from.x}
              y1={edge.from.y}
              x2={edge.to.x}
              y2={edge.to.y}
              class:highlighted
            />
          {/each}

          {#each graph.nodes as node (node.note.path)}
            {@const active = node.note.path === activeFilePath}
            {@const dimmed = !isMatch(node)}
            <g
              class="node"
              class:active
              class:dimmed
              onmouseenter={() => { hoveredPath = node.note.path; }}
              onmouseleave={() => { hoveredPath = null; }}
              onclick={() => { onopenFile?.(node.note.path); onclose?.(); }}
              role="button"
              tabindex="0"
              onkeydown={(e) => { if (e.key === "Enter") { onopenFile?.(node.note.path); onclose?.(); } }}
            >
              <circle cx={node.x} cy={node.y} r={Math.min(13, 5 + node.degree * 1.5)} />
              <text x={node.x} y={node.y + 18} text-anchor="middle">{node.note.name}</text>
            </g>
          {/each}
        </svg>
      {/if}
    </div>
  </div>
{/if}

<style>
  .gr-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.56); z-index: 260; }
  .gr-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 880px; max-width: 94vw; height: 620px; max-height: 86vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .gr-header {
    display: flex; justify-content: space-between; align-items: center; gap: 12px;
    padding: 12px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .gr-left { display: flex; align-items: baseline; gap: 10px; }
  .gr-left h2 { margin: 0; font-size: 15.5px; }
  .gr-meta { font-size: 12px; color: var(--color-muted); }
  .gr-controls { display: flex; align-items: center; gap: 10px; }
  .gr-controls input[type="text"] {
    padding: 4px 8px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-input-bg); color: var(--color-text); font-size: 12px;
  }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .gr-canvas { flex: 1; overflow: auto; display: flex; align-items: center; justify-content: center; background: var(--color-bg); }
  svg { width: 100%; height: 100%; transition: transform 120ms ease; }
  line { stroke: var(--color-border); stroke-width: 1.2; opacity: 0.7; }
  line.highlighted { stroke: var(--color-accent); stroke-width: 2.2; opacity: 1; }
  .node { cursor: pointer; }
  .node.dimmed { opacity: 0.2; }
  .node circle { fill: var(--color-muted); stroke: var(--color-bg); stroke-width: 1.5; transition: fill 120ms; }
  .node:hover circle, .node.active circle { fill: var(--color-accent); }
  .node text { font-size: 10px; fill: var(--color-text-secondary); pointer-events: none; }
  .empty { color: var(--color-muted); font-size: 13px; padding: 24px; text-align: center; }
</style>
