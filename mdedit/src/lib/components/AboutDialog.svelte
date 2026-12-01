<script lang="ts">
  import { fade, fly } from "svelte/transition";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
  }
  let { visible = false, onclose }: Props = $props();
</script>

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
    <p class="version">Version 1.0.0</p>
    <p class="tagline">A fast, offline Markdown editor and viewer.</p>
    <ul class="tech">
      <li>Tauri 2 · Rust · WebView2</li>
      <li>Svelte 5 · CodeMirror 6 · Vite</li>
      <li>pulldown-cmark · ammonia · syntect</li>
    </ul>
    <p class="copy">MIT License</p>
    <button onclick={onclose} aria-label="Close">Close</button>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed; inset: 0;
    background: rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(3px);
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
    border-radius: 12px;
    padding: 32px 40px;
    text-align: center;
    min-width: 320px;
    box-shadow: 0 20px 50px rgba(0, 0, 0, 0.35);
  }
  .logo {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 64px;
    height: 64px;
    border-radius: 14px;
    background: var(--color-accent-subtle);
    color: var(--color-accent);
    margin-bottom: 12px;
  }
  h1 { margin: 0 0 4px; font-size: 22px; font-weight: 700; color: var(--color-text); }
  .version { margin: 0 0 8px; color: var(--color-muted); font-size: 12px; }
  .tagline { margin: 0 0 16px; font-size: 14px; color: var(--color-text-secondary); }
  .tech {
    list-style: none; padding: 0; margin: 0 0 16px;
    font-size: 12px; color: var(--color-muted); line-height: 1.9;
  }
  .copy { font-size: 11px; color: var(--color-muted); margin: 0 0 20px; }
  button {
    padding: 7px 24px;
    background: var(--color-accent);
    color: #fff;
    border: none;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    font-weight: 500;
  }
  button:hover { background: var(--color-accent-hover); }
</style>
