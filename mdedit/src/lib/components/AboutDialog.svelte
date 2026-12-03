<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { getVersion } from "@tauri-apps/api/app";
  import { invoke } from "@tauri-apps/api/core";
  import { open as openExternal } from "@tauri-apps/plugin-shell";

  interface UpdateCheckResult {
    has_update: boolean;
    latest_version: string;
    tag_name: string;
    release_name: string;
    release_url: string;
    published_at: string;
    asset_name: string | null;
    download_url: string | null;
    asset_size: number | null;
    message: string;
  }

  interface Props {
    visible?: boolean;
    onclose?: () => void;
  }
  let { visible = false, onclose }: Props = $props();

  let appVersion = $state("1.0.0");
  const AUTHOR_EMAIL = "mritunjay@mritunjaylive.in";

  onMount(async () => {
    try {
      appVersion = await getVersion();
    } catch {
      // Fallback to default when running outside Tauri runtime (e.g. unit tests)
    }
  });
  let updateStatus = $state<string>("");
  let updateResult = $state<UpdateCheckResult | null>(null);
  let checking = $state(false);
  let installing = $state(false);
  let emailCopied = $state(false);

  function copyEmail() {
    navigator.clipboard?.writeText(AUTHOR_EMAIL).then(() => {
      emailCopied = true;
      setTimeout(() => { emailCopied = false; }, 1600);
    }).catch(() => {});
  }

  function handleKeydown(e: KeyboardEvent) {
    if (visible && e.key === "Escape") {
      e.preventDefault();
      onclose?.();
    }
  }

  async function checkUpdates() {
    checking = true;
    updateStatus = "Checking GitHub releases…";
    updateResult = null;
    try {
      const res = await invoke<UpdateCheckResult>("check_github_update", {
        currentVersion: appVersion,
      });
      updateResult = res;
      updateStatus = res.message;
    } catch (e) {
      updateStatus = `Could not reach GitHub (${e}).`;
    } finally {
      checking = false;
    }
  }

  async function installUpdate() {
    if (!updateResult?.download_url || !updateResult?.asset_name) {
      if (updateResult?.release_url) openExternal(updateResult.release_url);
      return;
    }
    installing = true;
    updateStatus = `Downloading ${updateResult.asset_name} from GitHub…`;
    try {
      await invoke<string>("download_and_install_update", {
        downloadUrl: updateResult.download_url,
        assetName: updateResult.asset_name,
      });
      updateStatus = `Installer launched (${updateResult.asset_name}). Follow the setup prompts to update.`;
    } catch (e) {
      updateStatus = `Update install failed (${e}). You can download manually from GitHub Releases.`;
    } finally {
      installing = false;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="about" transition:fly={{ y: -16, duration: 150 }} role="dialog" aria-label="About Tildex" aria-modal="true">
    <div class="logo">
      <svg width="48" height="48" viewBox="0 0 120 120" xmlns="http://www.w3.org/2000/svg">
        <rect width="120" height="120" rx="24" fill="#0F172A" />
        <path d="M36 24 H70 L88 42 V92 C88 94.2 86.2 96 84 96 H36 C33.8 96 32 94.2 32 92 V28 C32 25.8 33.8 24 36 24 Z" fill="none" stroke="#94A3B8" stroke-width="5" stroke-linejoin="round" />
        <path d="M70 24 V42 H88" fill="none" stroke="#94A3B8" stroke-width="5" stroke-linejoin="round" />
        <path d="M43 66 C50 56, 56 56, 60 64 C64 72, 70 72, 77 62" fill="none" stroke="#34D399" stroke-width="7" stroke-linecap="round" />
      </svg>
    </div>
    <h1>Tildex</h1>
    <p class="version">Version {appVersion} · Local-First Markdown Studio</p>
    <p class="tagline">
      A fast, offline Markdown &amp; plain-text editor, live preview studio, knowledge graph, and publisher built for privacy and speed.
    </p>

    <div class="details-box">
      <div class="detail-row">
        <span class="detail-label">Engine</span>
        <span class="detail-val">Tauri 2 · Rust · WebView2</span>
      </div>
      <div class="detail-row">
        <span class="detail-label">Editor &amp; UI</span>
        <span class="detail-val">Svelte 5 · CodeMirror 6 · Vite</span>
      </div>
      <div class="detail-row">
        <span class="detail-label">Rendering</span>
        <span class="detail-val">pulldown-cmark · syntect · KaTeX · Mermaid · ammonia</span>
      </div>
      <div class="detail-row">
        <span class="detail-label">License</span>
        <span class="detail-val">MIT License</span>
      </div>
    </div>

    <div class="creator-card">
      <div class="creator-line">Made with <span class="heart" aria-label="love">❤️</span> by <strong>Mritunjay Pandey</strong></div>
      <div class="contact-row">
        <a
          class="email-link"
          href="mailto:{AUTHOR_EMAIL}"
          onclick={(e) => { e.preventDefault(); openExternal(`mailto:${AUTHOR_EMAIL}`); }}
        >
          {AUTHOR_EMAIL}
        </a>
        <button type="button" class="copy-email-btn" onclick={copyEmail} title="Copy email address">
          {emailCopied ? "Copied!" : "Copy"}
        </button>
      </div>
    </div>

    {#if updateStatus}
      <p class="update-status">{updateStatus}</p>
    {/if}
    <div class="actions">
      <button type="button" class="secondary" onclick={checkUpdates} disabled={checking || installing}>
        {checking ? "Checking…" : "Check for Updates"}
      </button>
      {#if updateResult?.download_url && updateResult?.has_update}
        <button type="button" onclick={installUpdate} disabled={installing}>
          {installing ? "Updating…" : "Download & Install Update"}
        </button>
      {:else if updateResult?.release_url}
        <button type="button" class="secondary" onclick={() => updateResult?.release_url && openExternal(updateResult.release_url)}>
          Release Page
        </button>
      {/if}
      <button type="button" onclick={onclose} aria-label="Close">Close</button>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed; inset: 0;
    background: rgba(0, 0, 0, 0.62);
    z-index: 400;
  }
  .about {
    position: fixed;
    top: 50%; left: 50%;
    transform: translate(-50%, -50%);
    z-index: 401;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 14px;
    padding: 28px 32px;
    text-align: center;
    width: 440px;
    max-width: 92vw;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.45);
  }
  .logo {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 60px;
    height: 60px;
    border-radius: 14px;
    background: var(--color-accent-subtle);
    margin-bottom: 10px;
  }
  h1 { margin: 0 0 4px; font-size: 22px; font-weight: 700; color: var(--color-text); }
  .version { margin: 0 0 10px; color: var(--color-muted); font-size: 12px; font-weight: 500; }
  .tagline { margin: 0 0 16px; font-size: 13px; line-height: 1.5; color: var(--color-text-secondary); }

  .details-box {
    text-align: left;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: 8px;
    padding: 10px 14px;
    margin-bottom: 14px;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .detail-row {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    font-size: 12px;
    line-height: 1.4;
  }
  .detail-label {
    color: var(--color-muted);
    font-weight: 500;
    flex-shrink: 0;
  }
  .detail-val {
    color: var(--color-text-secondary);
    text-align: right;
  }

  .creator-card {
    background: var(--color-accent-subtle);
    border: 1px solid color-mix(in srgb, var(--color-accent) 28%, var(--color-border));
    border-radius: 8px;
    padding: 10px 14px;
    margin-bottom: 16px;
  }
  .creator-line {
    font-size: 13px;
    color: var(--color-text);
    margin-bottom: 5px;
  }
  .heart {
    display: inline-block;
  }
  .contact-row {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .email-link {
    font-size: 12.5px;
    color: var(--color-accent);
    text-decoration: none;
    font-family: var(--font-mono);
  }
  .email-link:hover {
    text-decoration: underline;
  }
  .copy-email-btn {
    padding: 2px 8px;
    font-size: 11px;
    background: var(--color-surface);
    color: var(--color-text-secondary);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }
  .copy-email-btn:hover {
    background: var(--color-hover);
    color: var(--color-text);
  }

  .update-status { font-size: 12px; color: var(--color-accent); margin: 0 0 12px; }
  .actions { display: flex; justify-content: center; gap: 8px; flex-wrap: wrap; }
  button {
    padding: 7px 18px;
    background: var(--color-accent);
    color: #fff;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    font-weight: 500;
  }
  button.secondary {
    background: var(--color-surface);
    color: var(--color-text);
    border: 1px solid var(--color-border);
  }
  button.secondary:hover { background: var(--color-hover); }
  button:disabled { opacity: 0.6; cursor: not-allowed; }
  button:hover { background: var(--color-accent-hover); }
</style>
