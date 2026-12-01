<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { settings, DEFAULT_EDITOR_FONT } from "../stores/settings";
  import type {
    Theme,
    PreviewStyle,
    UiDensity,
    PreviewWidth,
    EditorColorScheme,
  } from "../stores/settings";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
  }

  let { visible = false, onclose }: Props = $props();

  let contextMenuEnabled = $state(false);
  let contextMenuBusy = $state(false);
  let contextMenuError = $state("");

  $effect(() => {
    if (visible) {
      contextMenuError = "";
      invoke<boolean>("is_context_menu_registered")
        .then((val) => { contextMenuEnabled = val; })
        .catch(() => {});
    }
  });

  async function toggleContextMenu(enable: boolean) {
    contextMenuBusy = true;
    contextMenuError = "";
    try {
      if (enable) {
        await invoke("register_context_menu");
        contextMenuEnabled = true;
      } else {
        await invoke("unregister_context_menu");
        contextMenuEnabled = false;
      }
    } catch (e) {
      contextMenuError = String(e);
    } finally {
      contextMenuBusy = false;
    }
  }

  const accentPresets = [
    { label: "Blue", value: "#3b82f6" },
    { label: "Emerald", value: "#10b981" },
    { label: "Violet", value: "#8b5cf6" },
    { label: "Amber", value: "#f59e0b" },
    { label: "Rose", value: "#f43f5e" },
    { label: "Cyan", value: "#06b6d4" },
  ];

  const fontPresets = [
    { label: "JetBrains Mono (Default)", value: DEFAULT_EDITOR_FONT },
    { label: "Cascadia Code / Mono", value: "'Cascadia Code', 'Cascadia Mono', Consolas, monospace" },
    { label: "Fira Code", value: "'Fira Code', 'JetBrains Mono Variable', Consolas, monospace" },
    { label: "Consolas", value: "Consolas, 'Liberation Mono', monospace" },
    { label: "Inter (Sans-serif)", value: "'Inter Variable', 'Inter', system-ui, sans-serif" },
  ];

  function handleKeydown(e: KeyboardEvent) {
    if (visible && e.key === "Escape") {
      e.preventDefault();
      onclose?.();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="settings-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="settings-panel" transition:fly={{ y: -14, duration: 160 }} role="dialog" aria-label="Settings" aria-modal="true">
    <div class="settings-header">
      <div>
        <h2>Settings</h2>
        <p class="settings-subtitle">Changes apply immediately to UI, editor, and preview</p>
      </div>
      <button class="close-btn" onclick={onclose} aria-label="Close settings" title="Close (Escape)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>
      </button>
    </div>

    <div class="settings-body">
      <!-- UI Appearance -->
      <section>
        <h3>UI Appearance</h3>

        <label class="setting-row">
          <span class="setting-label">Theme</span>
          <select
            value={$settings.theme}
            onchange={(e) => settings.update(s => ({ ...s, theme: (e.target as HTMLSelectElement).value as Theme }))}
          >
            <option value="system">System</option>
            <option value="light">Light</option>
            <option value="dark">Dark (True Black)</option>
          </select>
        </label>

        <div class="setting-row">
          <span class="setting-label">Accent color</span>
          <div class="accent-controls">
            {#each accentPresets as preset}
              <button
                type="button"
                class="swatch"
                class:active={$settings.accentColor.toLowerCase() === preset.value}
                style="background: {preset.value}"
                title={preset.label}
                aria-label="Accent color {preset.label}"
                onclick={() => settings.update(s => ({ ...s, accentColor: preset.value }))}
              ></button>
            {/each}
            <input
              type="color"
              class="color-picker"
              value={$settings.accentColor}
              title="Custom accent color"
              aria-label="Custom accent color"
              oninput={(e) => settings.update(s => ({ ...s, accentColor: (e.target as HTMLInputElement).value }))}
            />
          </div>
        </div>

        <label class="setting-row">
          <span class="setting-label">UI density</span>
          <select
            value={$settings.uiDensity}
            onchange={(e) => settings.update(s => ({ ...s, uiDensity: (e.target as HTMLSelectElement).value as UiDensity }))}
          >
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
          </select>
        </label>

        <label class="setting-row">
          <span class="setting-label">UI font size (px)</span>
          <input
            type="number"
            min="11" max="16"
            value={$settings.uiFontSize}
            onchange={(e) => settings.update(s => ({ ...s, uiFontSize: Math.max(11, Math.min(16, parseInt((e.target as HTMLInputElement).value, 10) || 13)) }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Preview style</span>
          <select
            value={$settings.previewStyle}
            onchange={(e) => settings.update(s => ({ ...s, previewStyle: (e.target as HTMLSelectElement).value as PreviewStyle }))}
          >
            <option value="github">GitHub</option>
            <option value="serif">Serif article</option>
          </select>
        </label>

        <label class="setting-row">
          <span class="setting-label">Preview width</span>
          <select
            value={$settings.previewWidth}
            onchange={(e) => settings.update(s => ({ ...s, previewWidth: (e.target as HTMLSelectElement).value as PreviewWidth }))}
          >
            <option value="full">Full width</option>
            <option value="centered">Centered readable column</option>
          </select>
        </label>
      </section>

      <!-- Editor Appearance -->
      <section>
        <h3>Editor Appearance</h3>

        <label class="setting-row">
          <span class="setting-label">Syntax color scheme</span>
          <select
            value={$settings.editorColorScheme}
            onchange={(e) => settings.update(s => ({ ...s, editorColorScheme: (e.target as HTMLSelectElement).value as EditorColorScheme }))}
          >
            <option value="vivid">Vivid High-Contrast</option>
            <option value="monokai">Monokai Pro</option>
            <option value="solar">Solar Amber</option>
          </select>
        </label>

        <label class="setting-row">
          <span class="setting-label">Font preset</span>
          <select
            value={fontPresets.some(p => p.value === $settings.fontFamily) ? $settings.fontFamily : "custom"}
            onchange={(e) => {
              const val = (e.target as HTMLSelectElement).value;
              if (val !== "custom") settings.update(s => ({ ...s, fontFamily: val }));
            }}
          >
            {#each fontPresets as preset}
              <option value={preset.value}>{preset.label}</option>
            {/each}
            {#if !fontPresets.some(p => p.value === $settings.fontFamily)}
              <option value="custom">Custom</option>
            {/if}
          </select>
        </label>

        <label class="setting-row">
          <span class="setting-label">Font family</span>
          <input
            type="text"
            class="mono-input"
            value={$settings.fontFamily}
            onchange={(e) => settings.update(s => ({ ...s, fontFamily: (e.target as HTMLInputElement).value || DEFAULT_EDITOR_FONT }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Font size (px)</span>
          <input
            type="number"
            min="10" max="32"
            value={$settings.fontSize}
            onchange={(e) => settings.update(s => ({ ...s, fontSize: Math.max(10, Math.min(32, parseInt((e.target as HTMLInputElement).value, 10) || 14)) }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Line height</span>
          <input
            type="number"
            min="1" max="3" step="0.05"
            value={$settings.lineHeight}
            onchange={(e) => settings.update(s => ({ ...s, lineHeight: Math.max(1, Math.min(3, parseFloat((e.target as HTMLInputElement).value) || 1.65)) }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Tab size</span>
          <select
            value={String($settings.tabSize)}
            onchange={(e) => settings.update(s => ({ ...s, tabSize: parseInt((e.target as HTMLSelectElement).value, 10) || 2 }))}
          >
            <option value="2">2 spaces</option>
            <option value="4">4 spaces</option>
          </select>
        </label>

        <label class="setting-row">
          <span class="setting-label">Editor width % (split)</span>
          <input
            type="number"
            min="20" max="80"
            value={Math.round($settings.editorWidth)}
            onchange={(e) => settings.update(s => ({ ...s, editorWidth: Math.max(20, Math.min(80, parseInt((e.target as HTMLInputElement).value, 10) || 50)) }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Font ligatures</span>
          <input
            type="checkbox"
            class="toggle"
            checked={$settings.fontLigatures}
            onchange={(e) => settings.update(s => ({ ...s, fontLigatures: (e.target as HTMLInputElement).checked }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Highlight active line</span>
          <input
            type="checkbox"
            class="toggle"
            checked={$settings.highlightActiveLine}
            onchange={(e) => settings.update(s => ({ ...s, highlightActiveLine: (e.target as HTMLInputElement).checked }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Word wrap</span>
          <input
            type="checkbox"
            class="toggle"
            checked={$settings.wordWrap}
            onchange={(e) => settings.update(s => ({ ...s, wordWrap: (e.target as HTMLInputElement).checked }))}
          />
        </label>

        <label class="setting-row">
          <span class="setting-label">Line numbers</span>
          <input
            type="checkbox"
            class="toggle"
            checked={$settings.lineNumbers}
            onchange={(e) => settings.update(s => ({ ...s, lineNumbers: (e.target as HTMLInputElement).checked }))}
          />
        </label>

        <label class="setting-row disabled" title="Vim mode requires the @replit/codemirror-vim extension (not bundled)">
          <span class="setting-label">Vim keybindings <small>(not bundled)</small></span>
          <input
            type="checkbox"
            class="toggle"
            checked={false}
            disabled
          />
        </label>
      </section>

      <!-- Custom CSS -->
      <section>
        <h3>Custom preview CSS</h3>
        <textarea
          rows="5"
          placeholder="/* Optional CSS rules for the Markdown preview */"
          value={$settings.customCss}
          oninput={(e) => settings.update(s => ({ ...s, customCss: (e.target as HTMLTextAreaElement).value }))}
        ></textarea>
      </section>

      <!-- System Integration -->
      <section>
        <h3>System Integration</h3>

        <label class="setting-row">
          <span class="setting-label">
            Explorer "Open with Tildex" menu
            <small>(.md, .markdown, .mdown)</small>
          </span>
          <input
            type="checkbox"
            class="toggle"
            checked={contextMenuEnabled}
            disabled={contextMenuBusy}
            onchange={(e) => toggleContextMenu((e.target as HTMLInputElement).checked)}
          />
        </label>
        {#if contextMenuError}
          <p class="setting-error">{contextMenuError}</p>
        {/if}
      </section>
    </div>

    <div class="settings-footer">
      <button class="reset-btn" onclick={() => settings.reset()}>Reset to defaults</button>
      <button class="done-btn" onclick={onclose}>Done</button>
    </div>
  </div>
{/if}

<style>
  .settings-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    backdrop-filter: blur(3px);
    z-index: 200;
  }

  .settings-panel {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    z-index: 201;
    background: var(--color-surface-elevated);
    color: var(--color-text);
    border: 1px solid var(--color-border);
    border-radius: 12px;
    width: 540px;
    max-width: 94vw;
    max-height: 86vh;
    display: flex;
    flex-direction: column;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
    overflow: hidden;
  }

  .settings-header {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid var(--color-border);
    background: var(--color-surface);
  }

  .settings-header h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: var(--color-text);
  }

  .settings-subtitle {
    margin: 2px 0 0;
    font-size: 12px;
    color: var(--color-muted);
  }

  .close-btn {
    background: transparent;
    border: 1px solid transparent;
    cursor: pointer;
    padding: 5px;
    border-radius: 6px;
    color: var(--color-text-secondary);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.12s, color 0.12s;
  }

  .close-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .settings-body {
    overflow-y: auto;
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }

  section h3 {
    font-size: 11px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--color-muted);
    margin: 0 0 10px 0;
  }

  .setting-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 7px 0;
    font-size: 13px;
    color: var(--color-text);
    border-bottom: 1px solid var(--color-border-subtle);
  }

  .setting-row:last-child {
    border-bottom: none;
  }

  .setting-label {
    flex: 1;
    color: var(--color-text);
  }

  .setting-row.disabled {
    opacity: 0.5;
  }

  .setting-row small {
    color: var(--color-muted);
    font-size: 11px;
  }

  .setting-error {
    margin: 4px 0 0;
    font-size: 12px;
    color: var(--color-danger);
  }

  .setting-row input[type="text"],
  .setting-row input[type="number"],
  .setting-row select {
    width: 215px;
    padding: 6px 10px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    font-size: 13px;
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
    transition: border-color 0.12s;
  }

  .setting-row input[type="text"]:focus,
  .setting-row input[type="number"]:focus,
  .setting-row select:focus,
  textarea:focus {
    border-color: var(--color-accent);
  }

  .mono-input {
    font-family: var(--font-mono);
    font-size: 12px !important;
  }

  .accent-controls {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .swatch {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
    transition: transform 0.1s, border-color 0.1s;
  }

  .swatch:hover {
    transform: scale(1.1);
  }

  .swatch.active {
    border-color: var(--color-text);
    box-shadow: 0 0 0 2px var(--color-bg);
  }

  .color-picker {
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    background: transparent;
    cursor: pointer;
  }

  /* Toggle switch */
  .toggle {
    appearance: none;
    -webkit-appearance: none;
    width: 36px;
    height: 20px;
    border-radius: 999px;
    background: var(--color-border);
    position: relative;
    cursor: pointer;
    transition: background 0.15s;
    flex-shrink: 0;
  }

  .toggle::after {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
    transition: transform 0.15s;
  }

  .toggle:checked {
    background: var(--color-accent);
  }

  .toggle:checked::after {
    transform: translateX(16px);
  }

  .toggle:disabled {
    cursor: not-allowed;
  }

  textarea {
    width: 100%;
    padding: 10px 12px;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    font-family: var(--font-mono);
    font-size: 12px;
    resize: vertical;
    background: var(--color-bg);
    color: var(--color-text);
    outline: none;
  }

  .settings-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 20px;
    border-top: 1px solid var(--color-border);
    background: var(--color-surface);
  }

  .reset-btn {
    padding: 6px 14px;
    background: transparent;
    border: 1px solid var(--color-border);
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    color: var(--color-text-secondary);
    transition: background 0.12s, color 0.12s;
  }

  .reset-btn:hover {
    background: var(--color-toolbar-hover);
    color: var(--color-text);
  }

  .done-btn {
    padding: 6px 16px;
    background: var(--color-accent);
    border: 1px solid transparent;
    border-radius: 6px;
    cursor: pointer;
    font-size: 13px;
    font-weight: 500;
    color: #ffffff;
    transition: opacity 0.12s;
  }

  .done-btn:hover {
    opacity: 0.9;
  }
</style>
