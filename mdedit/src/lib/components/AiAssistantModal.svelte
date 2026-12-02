<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { settings } from "../stores/settings";
  import { toast } from "../stores/toast";

  interface Props {
    visible?: boolean;
    sourceText?: string;
    hasSelection?: boolean;
    onclose?: () => void;
    onapply?: (text: string, mode: "replace-selection" | "insert" | "replace-all") => void;
  }

  let { visible = false, sourceText = "", hasSelection = false, onclose, onapply }: Props = $props();

  let task = $state<"summarise" | "rewrite" | "grammar" | "translate" | "outline">("rewrite");
  let targetLang = $state("Spanish");
  let customPrompt = $state("");
  let resultText = $state("");
  let loading = $state(false);
  let errorMsg = $state("");

  async function runAssistant() {
    errorMsg = "";
    resultText = "";
    const text = sourceText.trim();
    if (!text) {
      errorMsg = "Document or selection is empty.";
      return;
    }

    const instructionMap = {
      summarise: "Summarize the following Markdown concisely with bullet points:",
      rewrite: "Rewrite and polish the following Markdown for clarity while preserving formatting:",
      grammar: "Fix all spelling, grammar, and punctuation issues in the following Markdown without changing meaning:",
      translate: `Translate the following Markdown into ${targetLang} while preserving all Markdown formatting:`,
      outline: "Generate a clean hierarchical Markdown heading outline for the following text:",
    };

    const prompt = customPrompt.trim()
      ? `${customPrompt.trim()}\n\n${text}`
      : `${instructionMap[task]}\n\n${text}`;

    const base = ($settings.aiBaseUrl || "http://localhost:11434/v1").replace(/\/+$/, "");
    const headers: Record<string, string> = { "Content-Type": "application/json" };
    if ($settings.aiApiKey.trim()) {
      headers.Authorization = `Bearer ${$settings.aiApiKey.trim()}`;
    }

    loading = true;
    try {
      const resp = await fetch(`${base}/chat/completions`, {
        method: "POST",
        headers,
        body: JSON.stringify({
          model: $settings.aiModel || "llama3.2",
          messages: [
            { role: "system", content: "You are an expert Markdown writing assistant. Return clean Markdown only." },
            { role: "user", content: prompt },
          ],
          temperature: 0.3,
        }),
      });
      if (!resp.ok) {
        const errBody = await resp.text();
        throw new Error(`HTTP ${resp.status}: ${errBody.slice(0, 180)}`);
      }
      const data = await resp.json();
      resultText = data?.choices?.[0]?.message?.content ?? "";
      if (!resultText) throw new Error("Empty completion returned by endpoint.");
    } catch (e) {
      errorMsg = `AI request failed (${base}). Configure an OpenAI-compatible or local Ollama endpoint in Settings. ${e}`;
    } finally {
      loading = false;
    }
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="ai-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="ai-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="AI Writing Assistant" aria-modal="true">
    <div class="ai-header">
      <div>
        <h2>AI Writing Assistant</h2>
        <p class="ai-sub">Endpoint: {$settings.aiBaseUrl} · Model: {$settings.aiModel} ({hasSelection ? "Selection" : "Document"})</p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    <div class="ai-body">
      <div class="task-pills">
        {#each [["summarise", "Summarise"], ["rewrite", "Rewrite"], ["grammar", "Fix Grammar"], ["translate", "Translate"], ["outline", "Outline"]] as [id, label] (id)}
          <button type="button" class:active={task === id} onclick={() => { task = id as typeof task; }}>{label}</button>
        {/each}
      </div>

      {#if task === "translate"}
        <label class="inline-row">
          <span>Target language:</span>
          <input type="text" bind:value={targetLang} />
        </label>
      {/if}

      <input
        type="text"
        class="custom-prompt"
        placeholder="Optional custom instruction…"
        bind:value={customPrompt}
      />

      <div class="run-row">
        <button type="button" class="btn-primary" disabled={loading} onclick={runAssistant}>
          {loading ? "Generating…" : "Run AI Action"}
        </button>
      </div>

      {#if errorMsg}
        <p class="err">{errorMsg}</p>
      {/if}

      {#if resultText}
        <textarea rows="10" bind:value={resultText}></textarea>
        <div class="apply-row">
          {#if hasSelection}
            <button type="button" class="btn-primary" onclick={() => { onapply?.(resultText, "replace-selection"); onclose?.(); }}>Replace Selection</button>
          {/if}
          <button type="button" class="btn-sec" onclick={() => { onapply?.(resultText, "insert"); onclose?.(); }}>Insert at Cursor</button>
          <button type="button" class="btn-sec" onclick={() => { navigator.clipboard?.writeText(resultText); toast.success("Copied AI output"); }}>Copy</button>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .ai-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 265; }
  .ai-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 640px; max-width: 94vw; max-height: 85vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5); z-index: 266; display: flex; flex-direction: column; overflow: hidden;
  }
  .ai-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .ai-header h2 { margin: 0; font-size: 15.5px; }
  .ai-sub { margin: 2px 0 0; font-size: 11px; color: var(--color-muted); }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .ai-body { padding: 16px 18px; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; }
  .task-pills { display: flex; flex-wrap: wrap; gap: 6px; }
  .task-pills button {
    padding: 5px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface-elevated); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .task-pills button.active { border-color: var(--color-accent); background: var(--color-accent-subtle); color: var(--color-accent); }
  .inline-row { display: flex; align-items: center; gap: 8px; font-size: 12.5px; }
  .custom-prompt, .inline-row input, textarea {
    padding: 7px 10px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-input-bg); color: var(--color-text); font-size: 12.5px; font-family: inherit;
  }
  textarea { font-family: var(--font-mono); resize: vertical; }
  .run-row, .apply-row { display: flex; gap: 8px; }
  .err { margin: 0; font-size: 12px; color: var(--color-danger); }
  .btn-sec {
    padding: 6px 12px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .btn-primary {
    padding: 6px 14px; border: none; border-radius: 6px;
    background: var(--color-accent); color: #fff; font-size: 12px; font-weight: 500; cursor: pointer;
  }
</style>
