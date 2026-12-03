<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { workspaceIndex } from "../stores/workspaceIndex";
  import { toast } from "../stores/toast";
  import OutlineSidebar from "./OutlineSidebar.svelte";
  import KnowledgePanel from "./KnowledgePanel.svelte";

  export type InspectorTab = "outline" | "links" | "git" | "history" | "stats";

  interface GitEntry {
    path: string;
    status: string;
    staged: boolean;
  }
  interface GitStatusResult {
    git_available: boolean;
    is_repo: boolean;
    branch: string;
    entries: GitEntry[];
  }
  interface SnapshotMeta {
    id: string;
    timestamp_ms: number;
    size_bytes: number;
    line_count: number;
  }

  interface Props {
    activeTab: InspectorTab;
    content?: string;
    cursorLine?: number;
    filePath?: string | null;
    title?: string;
    folderPath?: string | null;
    wordCount?: number;
    docWordGoal?: number;
    pomoRunning?: boolean;
    pomoSecondsLeft?: number;
    pomoMode?: "work" | "break";
    onselectTab?: (tab: InspectorTab) => void;
    onclose?: () => void;
    onjump?: (detail: { line: number }) => void;
    onreorderSection?: (detail: { fromIndex: number; toIndex: number }) => void;
    onopenFile?: (detail: { path: string; line?: number }) => void;
    onopenWikiLink?: (target: string) => void;
    onrefreshIndex?: () => void;
    onopenFullGit?: () => void;
    onopenFullHistory?: () => void;
    onopenFullStats?: () => void;
    onStartPomo?: (mode: "work" | "break") => void;
    onPausePomo?: () => void;
    onResetPomo?: () => void;
  }

  let {
    activeTab = "outline",
    content = "",
    cursorLine = 1,
    filePath = null,
    title = "Untitled",
    folderPath = null,
    wordCount = 0,
    docWordGoal = 0,
    pomoRunning = false,
    pomoSecondsLeft = 25 * 60,
    pomoMode = "work",
    onselectTab,
    onclose,
    onjump,
    onreorderSection,
    onopenFile,
    onopenWikiLink,
    onrefreshIndex,
    onopenFullGit,
    onopenFullHistory,
    onopenFullStats,
    onStartPomo,
    onPausePomo,
    onResetPomo,
  }: Props = $props();

  let gitStatus = $state<GitStatusResult | null>(null);
  let gitBusy = $state(false);
  let commitMsg = $state("");
  let snapshots = $state<SnapshotMeta[]>([]);
  let loadingSnaps = $state(false);

  async function loadGit() {
    if (!folderPath) {
      gitStatus = null;
      return;
    }
    try {
      gitStatus = await invoke<GitStatusResult>("git_status", { repoPath: folderPath });
    } catch {
      gitStatus = null;
    }
  }

  async function toggleGitStage(entry: GitEntry) {
    if (!folderPath) return;
    try {
      await invoke(entry.staged ? "git_unstage" : "git_stage", { repoPath: folderPath, path: entry.path });
      await loadGit();
    } catch (e) {
      toast.error(String(e));
    }
  }

  async function quickCommit() {
    if (!folderPath || !commitMsg.trim()) return;
    gitBusy = true;
    try {
      await invoke("git_commit", { repoPath: folderPath, message: commitMsg });
      commitMsg = "";
      toast.success("Committed changes");
      await loadGit();
    } catch (e) {
      toast.error(`Commit failed: ${e}`);
    } finally {
      gitBusy = false;
    }
  }

  async function loadHistory() {
    if (!filePath) {
      snapshots = [];
      return;
    }
    loadingSnaps = true;
    try {
      snapshots = await invoke<SnapshotMeta[]>("list_snapshots", { filePath });
    } catch {
      snapshots = [];
    } finally {
      loadingSnaps = false;
    }
  }

  $effect(() => {
    if (activeTab === "git") loadGit();
    if (activeTab === "history") loadHistory();
  });

  const statsSummary = $derived.by(() => {
    const plain = content.replace(/```[\s\S]*?```/g, " ").replace(/[#*_`>\[\]()]/g, " ");
    const sentences = Math.max(1, plain.split(/[.!?]+/).filter((s) => s.trim().length > 0).length);
    const readMin = Math.max(1, Math.ceil(wordCount / 220));
    const goalPct = docWordGoal > 0 ? Math.min(100, Math.round((wordCount / docWordGoal) * 100)) : null;
    return {
      sentences: wordCount > 0 ? sentences : 0,
      readMin: wordCount > 0 ? readMin : 0,
      chars: content.length,
      goalPct,
    };
  });

  const tabs: { id: InspectorTab; label: string; title: string }[] = [
    { id: "outline", label: "Outline", title: "Document Outline" },
    { id: "links", label: "Links", title: "Backlinks & Tags" },
    { id: "git", label: "Git", title: "Source Control" },
    { id: "history", label: "History", title: "Local Snapshots" },
    { id: "stats", label: "Stats", title: "Word Goal & Timer" },
  ];

  function fmtTimer(sec: number): string {
    return `${String(Math.floor(sec / 60)).padStart(2, "0")}:${String(sec % 60).padStart(2, "0")}`;
  }
</script>

<aside class="right-inspector" aria-label="Document Inspector">
  <div class="ri-bar">
    <div class="ri-tabs" role="tablist" aria-label="Inspector sections">
      {#each tabs as tab (tab.id)}
        <button
          type="button"
          role="tab"
          aria-selected={activeTab === tab.id}
          class="ri-tab"
          class:active={activeTab === tab.id}
          title={tab.title}
          onclick={() => onselectTab?.(tab.id)}
        >
          <span class="ri-tab-ico" aria-hidden="true">
            {#if tab.id === "outline"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="11" y1="12" x2="21" y2="12"/><line x1="11" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="7" cy="12" r="1"/><circle cx="7" cy="18" r="1"/></svg>
            {:else if tab.id === "links"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M10 13a5 5 0 007.54.54l3-3a5 5 0 00-7.07-7.07l-1.72 1.71"/><path d="M14 11a5 5 0 00-7.54-.54l-3 3a5 5 0 007.07 7.07l1.71-1.71"/></svg>
            {:else if tab.id === "git"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 009 9"/></svg>
            {:else if tab.id === "history"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 109-9 9.75 9.75 0 00-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/></svg>
            {:else if tab.id === "stats"}
              <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="20" x2="18" y2="10"/><line x1="12" y1="20" x2="12" y2="4"/><line x1="6" y1="20" x2="6" y2="14"/></svg>
            {/if}
          </span>
          <span>{tab.label}</span>
        </button>
      {/each}
    </div>
    <button type="button" class="ri-close" onclick={onclose} title="Close Inspector" aria-label="Close Inspector">×</button>
  </div>

  <div class="ri-body">
    {#if activeTab === "outline"}
      <OutlineSidebar {content} {cursorLine} {onjump} {onreorderSection} />
    {:else if activeTab === "links"}
      <KnowledgePanel
        activeFilePath={filePath}
        activeTitle={title}
        activeContent={content}
        {onopenFile}
        {onopenWikiLink}
        onrefreshIndex={() => {
          onrefreshIndex?.();
          if (folderPath) workspaceIndex.refresh(folderPath);
        }}
      />
    {:else if activeTab === "git"}
      <div class="ri-pane">
        <div class="ri-pane-head">
          <span>{gitStatus?.is_repo ? `Branch: ${gitStatus.branch}` : "Git"}</span>
          <div class="ri-head-actions">
            <button type="button" class="ri-mini-btn" onclick={loadGit} title="Refresh Git">↻</button>
            <button type="button" class="ri-mini-btn" onclick={onopenFullGit}>Diff View</button>
          </div>
        </div>
        {#if !folderPath}
          <p class="ri-muted">Open a workspace folder to inspect Git changes.</p>
        {:else if gitStatus && !gitStatus.git_available}
          <p class="ri-muted">Git CLI was not found on PATH.</p>
        {:else if gitStatus && !gitStatus.is_repo}
          <p class="ri-muted">This workspace is not a Git repository.</p>
          <button type="button" class="ri-btn" onclick={onopenFullGit}>Initialize Repository…</button>
        {:else if gitStatus}
          {#if gitStatus.entries.length === 0}
            <p class="ri-muted">Working tree clean.</p>
          {:else}
            <ul class="ri-list">
              {#each gitStatus.entries.slice(0, 60) as entry (`${entry.staged}:${entry.path}`)}
                <li class="ri-row">
                  <span class="ri-badge">{entry.status}</span>
                  <button type="button" class="ri-item-name" onclick={() => onopenFile?.({ path: `${folderPath}/${entry.path}` })} title={entry.path}>
                    {entry.path.split(/[\\/]/).pop()}
                  </button>
                  <button type="button" class="ri-mini-btn" onclick={() => toggleGitStage(entry)}>
                    {entry.staged ? "Unstage" : "Stage"}
                  </button>
                </li>
              {/each}
            </ul>
            <div class="ri-commit">
              <input type="text" placeholder="Commit message…" bind:value={commitMsg} onkeydown={(e) => { if (e.key === "Enter") quickCommit(); }} />
              <button type="button" class="ri-btn" disabled={gitBusy || !commitMsg.trim()} onclick={quickCommit}>Commit</button>
            </div>
          {/if}
        {/if}
      </div>
    {:else if activeTab === "history"}
      <div class="ri-pane">
        <div class="ri-pane-head">
          <span>Snapshots ({snapshots.length})</span>
          <div class="ri-head-actions">
            {#if filePath}
              <button
                type="button"
                class="ri-mini-btn"
                onclick={async () => {
                  await invoke("save_snapshot", { filePath, content });
                  await loadHistory();
                }}
              >+ Save</button>
            {/if}
            <button type="button" class="ri-mini-btn" onclick={onopenFullHistory}>Full Diff</button>
          </div>
        </div>
        {#if !filePath}
          <p class="ri-muted">Save file to disk to track local snapshots.</p>
        {:else if loadingSnaps}
          <p class="ri-muted">Loading snapshots…</p>
        {:else if snapshots.length === 0}
          <p class="ri-muted">No snapshots saved yet.</p>
        {:else}
          <ul class="ri-list">
            {#each snapshots.slice(0, 40) as snap (snap.id)}
              <li>
                <button type="button" class="ri-snap-btn" onclick={onopenFullHistory}>
                  <span>{new Date(snap.timestamp_ms).toLocaleString()}</span>
                  <span class="ri-muted">{snap.line_count} lines · {snap.size_bytes} B</span>
                </button>
              </li>
            {/each}
          </ul>
        {/if}
      </div>
    {:else if activeTab === "stats"}
      <div class="ri-pane">
        <div class="ri-pane-head">
          <span>Writing Metrics</span>
          <button type="button" class="ri-mini-btn" onclick={onopenFullStats}>Readability</button>
        </div>
        <div class="ri-stat-grid">
          <div class="ri-stat"><span class="ri-stat-v">{wordCount}</span><span class="ri-stat-k">Words</span></div>
          <div class="ri-stat"><span class="ri-stat-v">{statsSummary.chars}</span><span class="ri-stat-k">Chars</span></div>
          <div class="ri-stat"><span class="ri-stat-v">{statsSummary.sentences}</span><span class="ri-stat-k">Sentences</span></div>
          <div class="ri-stat"><span class="ri-stat-v">{statsSummary.readMin}m</span><span class="ri-stat-k">Read Time</span></div>
        </div>
        {#if statsSummary.goalPct !== null}
          <div class="ri-goal">
            <div class="ri-goal-top">
              <span>Word Goal</span>
              <span>{wordCount} / {docWordGoal} ({statsSummary.goalPct}%)</span>
            </div>
            <div class="ri-goal-bar"><div class="ri-goal-fill" style="width: {statsSummary.goalPct}%"></div></div>
          </div>
        {/if}
        <div class="ri-pomo">
          <div class="ri-pomo-time">{fmtTimer(pomoSecondsLeft)} <span class="ri-muted">({pomoMode})</span></div>
          <div class="ri-pomo-btns">
            {#if !pomoRunning}
              <button type="button" class="ri-btn" onclick={() => onStartPomo?.("work")}>Focus 25m</button>
              <button type="button" class="ri-mini-btn" onclick={() => onStartPomo?.("break")}>Break 5m</button>
            {:else}
              <button type="button" class="ri-mini-btn" onclick={onPausePomo}>Pause</button>
              <button type="button" class="ri-mini-btn" onclick={onResetPomo}>Reset</button>
            {/if}
          </div>
        </div>
      </div>
    {/if}
  </div>
</aside>

<style>
  .right-inspector {
    width: 272px;
    min-width: 230px;
    max-width: 340px;
    border-left: 1px solid var(--color-border);
    background: var(--color-sidebar-bg);
    color: var(--color-text);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    flex-shrink: 0;
  }

  .ri-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 4px 6px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface);
    gap: 4px;
  }

  .ri-tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    overflow-x: auto;
  }

  .ri-tab {
    padding: 4px 6px;
    border: 1px solid transparent;
    border-radius: 5px;
    background: transparent;
    color: var(--color-muted);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
    transition: opacity 0.12s, background 0.12s, color 0.12s;
  }

  .ri-tab-ico {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.85;
  }

  .ri-tab:hover {
    color: var(--color-text);
    background: var(--color-toolbar-hover);
  }

  .ri-tab.active {
    background: var(--color-accent-subtle);
    color: var(--color-accent);
  }

  .ri-close {
    border: none;
    background: transparent;
    color: var(--color-muted);
    cursor: pointer;
    font-size: 16px;
    line-height: 1;
    padding: 2px 6px;
    border-radius: 4px;
  }

  .ri-close:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .ri-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .ri-pane {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .ri-pane-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 11.5px;
    font-weight: 600;
    color: var(--color-text-secondary);
  }

  .ri-head-actions {
    display: flex;
    gap: 4px;
  }

  .ri-mini-btn {
    padding: 2px 7px;
    border: 1px solid var(--color-border);
    border-radius: 4px;
    background: var(--color-surface);
    color: var(--color-text-secondary);
    font-size: 11px;
    cursor: pointer;
  }

  .ri-mini-btn:hover {
    color: var(--color-text);
    border-color: var(--color-accent);
  }

  .ri-btn {
    padding: 5px 10px;
    border: none;
    border-radius: 5px;
    background: var(--color-accent);
    color: #fff;
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .ri-btn:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .ri-muted {
    margin: 0;
    font-size: 11.5px;
    color: var(--color-muted);
    line-height: 1.45;
  }

  .ri-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .ri-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px;
    border-radius: 5px;
    border: 1px solid var(--color-border-subtle);
    background: var(--color-surface);
  }

  .ri-badge {
    font-family: var(--font-mono);
    font-size: 10.5px;
    font-weight: 700;
    color: var(--color-accent);
    min-width: 14px;
  }

  .ri-item-name {
    flex: 1;
    border: none;
    background: transparent;
    text-align: left;
    font-size: 11.5px;
    color: var(--color-text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    cursor: pointer;
  }

  .ri-commit {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-top: 4px;
  }

  .ri-commit input {
    padding: 5px 8px;
    border: 1px solid var(--color-border);
    border-radius: 5px;
    background: var(--color-bg);
    color: var(--color-text);
    font-size: 11.5px;
  }

  .ri-snap-btn {
    width: 100%;
    text-align: left;
    padding: 6px 8px;
    border: 1px solid var(--color-border-subtle);
    border-radius: 5px;
    background: var(--color-surface);
    color: var(--color-text);
    font-size: 11.5px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    cursor: pointer;
  }

  .ri-snap-btn:hover {
    border-color: var(--color-accent);
  }

  .ri-stat-grid {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 6px;
  }

  .ri-stat {
    padding: 8px;
    border-radius: 6px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .ri-stat-v {
    font-size: 16px;
    font-weight: 700;
    color: var(--color-text);
  }

  .ri-stat-k {
    font-size: 10.5px;
    color: var(--color-muted);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .ri-goal {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11px;
  }

  .ri-goal-top {
    display: flex;
    justify-content: space-between;
    color: var(--color-text-secondary);
  }

  .ri-goal-bar {
    height: 6px;
    border-radius: 999px;
    background: var(--color-border);
    overflow: hidden;
  }

  .ri-goal-fill {
    height: 100%;
    background: var(--color-accent);
  }

  .ri-pomo {
    margin-top: 4px;
    padding: 10px;
    border-radius: 6px;
    border: 1px solid var(--color-border);
    background: var(--color-surface);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .ri-pomo-time {
    font-family: var(--font-mono);
    font-size: 16px;
    font-weight: 600;
  }

  .ri-pomo-btns {
    display: flex;
    gap: 6px;
  }
</style>
