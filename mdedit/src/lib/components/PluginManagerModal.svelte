<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { settings, type PluginItem } from "../stores/settings";
  import { toast } from "../stores/toast";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
    onrunPlugin?: (plugin: PluginItem) => Promise<void> | void;
  }

  let { visible = false, onclose, onrunPlugin }: Props = $props();
  let newName = $state("");
  let newHook = $state<"command" | "onSave">("command");
  let newCode = $state(
    "// Sandbox worker API (async): await api.getContent(), await api.setContent(s), await api.insertText(s), await api.getFilePath(), await api.notify(msg)\nawait api.notify('Hello from Tildex sandboxed plugin!');"
  );

  function addPlugin() {
    if (!newName.trim() || !newCode.trim()) return;
    const item: PluginItem = {
      id: `plg-${Date.now()}`,
      name: newName.trim(),
      enabled: true,
      hook: newHook,
      code: newCode,
    };
    settings.update((s) => ({ ...s, plugins: [...s.plugins, item] }));
    newName = "";
    toast.success(`Added plugin "${item.name}"`);
  }

  function removePlugin(id: string) {
    settings.update((s) => ({ ...s, plugins: s.plugins.filter((p) => p.id !== id) }));
  }

  function togglePlugin(id: string) {
    settings.update((s) => ({
      ...s,
      plugins: s.plugins.map((p) => (p.id === id ? { ...p, enabled: !p.enabled } : p)),
    }));
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="plg-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="plg-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Plugins and Hooks" aria-modal="true">
    <div class="plg-header">
      <div>
        <h2>Plugins & Automation Hooks</h2>
        <p class="plg-sub">Register custom JavaScript commands or automatic on-save hooks</p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    <div class="plg-body">
      {#if $settings.plugins.length > 0}
        <div class="plg-list">
          {#each $settings.plugins as plg (plg.id)}
            <div class="plg-card">
              <div class="plg-top">
                <label class="plg-chk">
                  <input type="checkbox" checked={plg.enabled} onchange={() => togglePlugin(plg.id)} />
                  <strong>{plg.name}</strong>
                  <span class="badge">{plg.hook}</span>
                </label>
                <div class="plg-btns">
                  <button type="button" onclick={() => onrunPlugin?.(plg)}>Run</button>
                  <button type="button" class="danger" onclick={() => removePlugin(plg.id)}>Delete</button>
                </div>
              </div>
              <pre>{plg.code}</pre>
            </div>
          {/each}
        </div>
      {/if}

      <div class="new-plg">
        <h3>Add New Plugin / Hook</h3>
        <div class="row">
          <input type="text" placeholder="Plugin name (e.g. Auto Title Case)" bind:value={newName} />
          <select bind:value={newHook}>
            <option value="command">Command</option>
            <option value="onSave">On Save Hook</option>
          </select>
        </div>
        <textarea rows="5" bind:value={newCode}></textarea>
        <button type="button" class="btn-primary" onclick={addPlugin}>Add Plugin</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .plg-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .plg-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 640px; max-width: 94vw; max-height: 85vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5); z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .plg-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .plg-header h2 { margin: 0; font-size: 15.5px; }
  .plg-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .plg-body { padding: 16px 18px; overflow-y: auto; display: flex; flex-direction: column; gap: 14px; }
  .plg-list { display: flex; flex-direction: column; gap: 8px; }
  .plg-card { border: 1px solid var(--color-border); border-radius: 8px; padding: 10px 12px; background: var(--color-surface-elevated); }
  .plg-top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; }
  .plg-chk { display: flex; align-items: center; gap: 6px; font-size: 13px; }
  .badge { font-size: 10.5px; padding: 1px 6px; border-radius: 999px; background: var(--color-accent-subtle); color: var(--color-accent); }
  .plg-btns { display: flex; gap: 6px; }
  .plg-btns button {
    padding: 3px 9px; border: 1px solid var(--color-border); border-radius: 5px;
    background: var(--color-surface); color: var(--color-text); font-size: 11.5px; cursor: pointer;
  }
  .plg-btns button.danger { color: var(--color-danger); }
  pre { margin: 0; font-family: var(--font-mono); font-size: 11px; color: var(--color-muted); white-space: pre-wrap; max-height: 90px; overflow: auto; }
  .new-plg { display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--color-border); padding-top: 12px; }
  .new-plg h3 { margin: 0; font-size: 13px; }
  .row { display: flex; gap: 8px; }
  .row input { flex: 1; }
  input, select, textarea {
    padding: 6px 8px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-input-bg); color: var(--color-text); font-size: 12px;
  }
  textarea { font-family: var(--font-mono); resize: vertical; }
  .btn-primary {
    align-self: flex-start; padding: 6px 14px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
</style>
