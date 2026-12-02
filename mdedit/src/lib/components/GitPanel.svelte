<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { fade, fly } from "svelte/transition";
  import { toast } from "../stores/toast";

  interface GitFileEntry {
    path: string;
    status: string;
    staged: boolean;
  }

  interface GitStatusResult {
    git_available: boolean;
    is_repo: boolean;
    branch: string;
    entries: GitFileEntry[];
  }

  interface Props {
    visible?: boolean;
    folderPath?: string | null;
    onclose?: () => void;
    onopenFile?: (path: string) => void;
  }

  let { visible = false, folderPath = null, onclose, onopenFile }: Props = $props();

  let statusData = $state<GitStatusResult | null>(null);
  let selectedDiff = $state("");
  let selectedLabel = $state("");
  let commitMessage = $state("");
  let busy = $state(false);
  let branches = $state<string[]>([]);
  let newBranchName = $state("");

  async function refreshStatus() {
    if (!folderPath) {
      statusData = null;
      return;
    }
    try {
      statusData = await invoke<GitStatusResult>("git_status", { repoPath: folderPath });
      if (statusData.is_repo) {
        branches = await invoke<string[]>("git_branches", { repoPath: folderPath }).catch(() => []);
      }
    } catch (e) {
      toast.error(`Git error: ${e}`);
    }
  }

  async function switchBranch(branch: string, create = false) {
    if (!folderPath || !branch.trim()) return;
    try {
      await invoke("git_checkout", { repoPath: folderPath, branch, create });
      newBranchName = "";
      toast.success(`Switched to ${branch}`);
      await refreshStatus();
    } catch (e) {
      toast.error(`Checkout failed: ${e}`);
    }
  }

  async function runRemoteOp(op: "git_fetch" | "git_pull" | "git_push") {
    if (!folderPath) return;
    busy = true;
    try {
      const msg = await invoke<string>(op, { repoPath: folderPath });
      toast.success(msg || "Done");
      await refreshStatus();
    } catch (e) {
      toast.error(`Git ${op.replace("git_", "")} failed: ${e}`);
    } finally {
      busy = false;
    }
  }

  async function handleInit() {
    if (!folderPath) return;
    try {
      await invoke("git_init", { repoPath: folderPath });
      toast.success("Initialized Git repository");
      await refreshStatus();
    } catch (e) {
      toast.error(`git init failed: ${e}`);
    }
  }

  async function viewDiff(entry: GitFileEntry) {
    if (!folderPath) return;
    selectedLabel = `${entry.staged ? "[Staged] " : ""}${entry.path}`;
    try {
      selectedDiff = await invoke<string>("git_diff", {
        repoPath: folderPath,
        filePath: entry.path,
        staged: entry.staged,
      });
    } catch (e) {
      selectedDiff = `Error: ${e}`;
    }
  }

  async function toggleStage(entry: GitFileEntry) {
    if (!folderPath) return;
    try {
      if (entry.staged) {
        await invoke("git_unstage", { repoPath: folderPath, path: entry.path });
      } else {
        await invoke("git_stage", { repoPath: folderPath, path: entry.path });
      }
      await refreshStatus();
    } catch (e) {
      toast.error(`Git stage error: ${e}`);
    }
  }

  async function handleCommit() {
    if (!folderPath || !commitMessage.trim()) return;
    busy = true;
    try {
      await invoke<string>("git_commit", {
        repoPath: folderPath,
        message: commitMessage,
      });
      commitMessage = "";
      selectedDiff = "";
      selectedLabel = "";
      toast.success("Committed changes");
      await refreshStatus();
    } catch (e) {
      toast.error(`Commit failed: ${e}`);
    } finally {
      busy = false;
    }
  }

  $effect(() => {
    if (visible && folderPath) {
      refreshStatus();
    }
  });

  function handleKeydown(e: KeyboardEvent) {
    if (visible && e.key === "Escape") {
      e.preventDefault();
      onclose?.();
    }
  }

  const staged = $derived(statusData?.entries.filter((e) => e.staged) ?? []);
  const unstaged = $derived(statusData?.entries.filter((e) => !e.staged) ?? []);
</script>

<svelte:window onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="git-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="git-dialog" transition:fly={{ y: -12, duration: 160 }} role="dialog" aria-label="Git Status and Commit" aria-modal="true">
    <div class="git-header">
      <div>
        <h2>Git Source Control</h2>
        <p class="git-sub">
          {#if statusData?.is_repo}
            Branch: <strong>{statusData.branch}</strong> · {folderPath}
          {:else}
            {folderPath ?? "No workspace folder open"}
          {/if}
        </p>
      </div>
      <div class="git-header-actions">
        {#if statusData?.is_repo}
          <select
            class="branch-sel"
            value={statusData.branch}
            aria-label="Switch branch"
            onchange={(e) => switchBranch((e.target as HTMLSelectElement).value, false)}
          >
            {#each branches as br (br)}
              <option value={br}>{br}</option>
            {/each}
          </select>
          <button type="button" class="btn-sec" disabled={busy} onclick={() => runRemoteOp("git_fetch")}>Fetch</button>
          <button type="button" class="btn-sec" disabled={busy} onclick={() => runRemoteOp("git_pull")}>Pull</button>
          <button type="button" class="btn-sec" disabled={busy} onclick={() => runRemoteOp("git_push")}>Push</button>
        {/if}
        <button type="button" class="btn-sec" onclick={refreshStatus}>Refresh</button>
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close Git panel">×</button>
      </div>
    </div>

    {#if !folderPath}
      <p class="empty-msg">Open a workspace folder first to use Git source control.</p>
    {:else if statusData && !statusData.git_available}
      <p class="empty-msg"><code>git</code> CLI was not found in PATH.</p>
    {:else if statusData && !statusData.is_repo}
      <div class="empty-box">
        <p>This folder is not a Git repository yet.</p>
        <button type="button" class="btn-primary" onclick={handleInit}>Initialize Git Repository</button>
      </div>
    {:else if statusData}
      <div class="git-body">
        <div class="git-left">
          <div class="commit-box">
            <textarea
              rows="2"
              placeholder="Commit message…"
              bind:value={commitMessage}
            ></textarea>
            <button
              type="button"
              class="btn-primary"
              disabled={busy || staged.length === 0 || !commitMessage.trim()}
              onclick={handleCommit}
            >
              Commit Staged ({staged.length})
            </button>
            <div class="new-branch-row">
              <input type="text" placeholder="New branch…" bind:value={newBranchName} onkeydown={(e) => { if (e.key === "Enter") switchBranch(newBranchName, true); }} />
              <button type="button" class="btn-sec" onclick={() => switchBranch(newBranchName, true)}>Create</button>
            </div>
          </div>

          <div class="changes-list">
            <h4>Staged Changes ({staged.length})</h4>
            {#each staged as entry (`s:${entry.path}`)}
              <div class="change-row">
                <button type="button" class="file-btn" onclick={() => viewDiff(entry)} title={entry.path}>
                  <span class="badge">{entry.status}</span>
                  <span class="name">{entry.path}</span>
                </button>
                <button type="button" class="mini-btn" title="Unstage" onclick={() => toggleStage(entry)}>−</button>
              </div>
            {/each}

            <h4>Changes ({unstaged.length})</h4>
            {#each unstaged as entry (`u:${entry.path}`)}
              <div class="change-row">
                <button
                  type="button"
                  class="file-btn"
                  onclick={() => viewDiff(entry)}
                  ondblclick={() => {
                    if (folderPath) {
                      const sep = folderPath.includes("\\") ? "\\" : "/";
                      onopenFile?.(`${folderPath}${sep}${entry.path.replace(/\//g, sep)}`);
                    }
                  }}
                  title={entry.path}
                >
                  <span class="badge warn">{entry.status}</span>
                  <span class="name">{entry.path}</span>
                </button>
                <button type="button" class="mini-btn" title="Stage" onclick={() => toggleStage(entry)}>+</button>
              </div>
            {/each}
          </div>
        </div>

        <div class="git-right">
          <div class="diff-head">{selectedLabel || "Select a file to inspect diff"}</div>
          <pre class="git-diff">{selectedDiff || "No diff selected."}</pre>
        </div>
      </div>
    {/if}
  </div>
{/if}

<style>
  .git-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .git-dialog {
    position: fixed;
    top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 880px; max-width: 94vw; height: 600px; max-height: 86vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .git-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border);
    background: var(--color-surface-elevated);
  }
  .git-header h2 { margin: 0; font-size: 15.5px; }
  .git-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .git-header-actions { display: flex; gap: 6px; align-items: center; flex-wrap: wrap; }
  .branch-sel {
    padding: 4px 8px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-input-bg); color: var(--color-text); font-size: 12px;
  }
  .new-branch-row { display: flex; gap: 4px; margin-top: 2px; }
  .new-branch-row input {
    flex: 1; min-width: 0; padding: 4px 6px; border: 1px solid var(--color-border);
    border-radius: 5px; background: var(--color-input-bg); color: var(--color-text); font-size: 11.5px;
  }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; padding: 0 6px; }
  .btn-sec {
    padding: 5px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .btn-primary {
    padding: 6px 12px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
  .btn-primary:disabled { opacity: 0.5; cursor: not-allowed; }
  .empty-msg, .empty-box { padding: 24px; font-size: 13px; color: var(--color-muted); }
  .git-body { display: flex; flex: 1; overflow: hidden; }
  .git-left {
    width: 300px; border-right: 1px solid var(--color-border); display: flex; flex-direction: column; overflow: hidden;
  }
  .commit-box { padding: 10px; border-bottom: 1px solid var(--color-border); display: flex; flex-direction: column; gap: 8px; }
  .commit-box textarea {
    width: 100%; resize: vertical; padding: 6px 8px; border: 1px solid var(--color-border);
    border-radius: 6px; background: var(--color-input-bg); color: var(--color-text); font-family: inherit; font-size: 12.5px;
  }
  .changes-list { flex: 1; overflow-y: auto; padding: 8px 10px; }
  .changes-list h4 { margin: 10px 0 6px; font-size: 11px; text-transform: uppercase; color: var(--color-muted); }
  .change-row { display: flex; align-items: center; gap: 4px; }
  .file-btn {
    flex: 1; min-width: 0; display: flex; align-items: center; gap: 6px; padding: 4px 6px;
    border: none; border-radius: 5px; background: transparent; color: var(--color-text); text-align: left; cursor: pointer; font-size: 12px;
  }
  .file-btn:hover { background: var(--color-hover); }
  .file-btn .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .badge { font-family: var(--font-mono); font-size: 10.5px; color: var(--color-success); width: 14px; text-align: center; }
  .badge.warn { color: var(--color-dirty); }
  .mini-btn {
    width: 22px; height: 22px; border: 1px solid var(--color-border); border-radius: 4px;
    background: var(--color-surface); color: var(--color-text); cursor: pointer; font-size: 13px; line-height: 1;
  }
  .git-right { flex: 1; display: flex; flex-direction: column; overflow: hidden; }
  .diff-head { padding: 8px 14px; border-bottom: 1px solid var(--color-border); font-size: 12px; color: var(--color-muted); }
  .git-diff {
    flex: 1; margin: 0; padding: 12px 14px; overflow: auto;
    font-family: var(--font-mono); font-size: 12px; line-height: 1.5; white-space: pre;
  }
</style>
