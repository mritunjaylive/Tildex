<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { encryptMarkdown, decryptMarkdown } from "../crypto";
  import { toast } from "../stores/toast";

  interface Props {
    visible?: boolean;
    mode?: "encrypt" | "decrypt";
    content?: string;
    onclose?: () => void;
    oncomplete?: (result: string, mode: "encrypt" | "decrypt") => void;
  }

  let { visible = false, mode = "encrypt", content = "", onclose, oncomplete }: Props = $props();
  let passphrase = $state("");
  let confirmPass = $state("");
  let errorMsg = $state("");
  let busy = $state(false);

  $effect(() => {
    if (visible) {
      passphrase = "";
      confirmPass = "";
      errorMsg = "";
    }
  });

  async function submit() {
    errorMsg = "";
    if (!passphrase) {
      errorMsg = "Enter a passphrase.";
      return;
    }
    if (mode === "encrypt" && passphrase !== confirmPass) {
      errorMsg = "Passphrases do not match.";
      return;
    }

    busy = true;
    try {
      const out =
        mode === "encrypt"
          ? await encryptMarkdown(content, passphrase)
          : await decryptMarkdown(content, passphrase);
      oncomplete?.(out, mode);
      toast.success(mode === "encrypt" ? "Encrypted with AES-256-GCM" : "Note decrypted");
      onclose?.();
    } catch (e) {
      errorMsg = mode === "decrypt" ? "Wrong passphrase or corrupted file." : String(e);
    } finally {
      busy = false;
    }
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="enc-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="enc-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Note Encryption" aria-modal="true">
    <div class="enc-header">
      <h2>{mode === "encrypt" ? "Encrypt Note (AES-256-GCM)" : "Decrypt Protected Note"}</h2>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    <div class="enc-body">
      <p class="desc">
        {mode === "encrypt"
          ? "Encrypts the current note locally using PBKDF2-SHA256 + AES-256-GCM. Save with .tildex-enc or .md.enc."
          : "Enter the passphrase used to lock this note."}
      </p>

      <label>
        <span>Passphrase</span>
        <input type="password" bind:value={passphrase} placeholder="Enter passphrase…" onkeydown={(e) => { if (e.key === "Enter" && mode === "decrypt") submit(); }} />
      </label>

      {#if mode === "encrypt"}
        <label>
          <span>Confirm passphrase</span>
          <input type="password" bind:value={confirmPass} placeholder="Confirm passphrase…" onkeydown={(e) => { if (e.key === "Enter") submit(); }} />
        </label>
      {/if}

      {#if errorMsg}
        <p class="err">{errorMsg}</p>
      {/if}
    </div>

    <div class="enc-footer">
      <button type="button" class="btn-sec" onclick={onclose}>Cancel</button>
      <button type="button" class="btn-primary" disabled={busy} onclick={submit}>
        {busy ? "Processing…" : mode === "encrypt" ? "Encrypt Buffer" : "Decrypt Buffer"}
      </button>
    </div>
  </div>
{/if}

<style>
  .enc-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .enc-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 420px; max-width: 92vw;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5); z-index: 261; overflow: hidden;
  }
  .enc-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .enc-header h2 { margin: 0; font-size: 15px; }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .enc-body { padding: 16px 18px; display: flex; flex-direction: column; gap: 12px; }
  .desc { margin: 0; font-size: 12px; color: var(--color-muted); line-height: 1.45; }
  label { display: flex; flex-direction: column; gap: 4px; font-size: 12.5px; }
  input {
    padding: 6px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-input-bg); color: var(--color-text); font-size: 13px;
  }
  .err { margin: 0; font-size: 12px; color: var(--color-danger); }
  .enc-footer {
    display: flex; justify-content: flex-end; gap: 8px;
    padding: 12px 18px; border-top: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .btn-sec {
    padding: 6px 12px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .btn-primary {
    padding: 6px 14px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
</style>
