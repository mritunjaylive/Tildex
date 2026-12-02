<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { settings } from "../stores/settings";

  interface Props {
    visible?: boolean;
    content?: string;
    wordCount?: number;
    pomoRunning?: boolean;
    pomoSecondsLeft?: number;
    pomoMode?: "work" | "break";
    onclose?: () => void;
    onStartPomo?: (mode: "work" | "break") => void;
    onPausePomo?: () => void;
    onResetPomo?: () => void;
  }

  let {
    visible = false,
    content = "",
    wordCount = 0,
    pomoRunning = false,
    pomoSecondsLeft = 25 * 60,
    pomoMode = "work",
    onclose,
    onStartPomo,
    onPausePomo,
    onResetPomo,
  }: Props = $props();

  const STOPWORDS = new Set([
    "the", "and", "that", "this", "with", "for", "from", "are", "was", "were", "have", "has",
    "not", "but", "you", "your", "can", "will", "into", "about", "when", "where", "which",
    "their", "there", "they", "been", "being", "than", "then", "also", "just", "more", "some",
  ]);

  function countSyllables(word: string): number {
    const clean = word.toLowerCase().replace(/[^a-z]/g, "");
    if (!clean) return 0;
    if (clean.length <= 3) return 1;
    const stripped = clean.replace(/(?:[^laeiouy]es|ed|[^laeiouy]e)$/, "").replace(/^y/, "");
    const matches = stripped.match(/[aeiouy]{1,2}/g);
    return Math.max(1, matches ? matches.length : 1);
  }

  const analysis = $derived.by(() => {
    const plain = content.replace(/```[\s\S]*?```/g, " ").replace(/[#*_`>\[\]()]/g, " ");
    const words = plain.match(/[A-Za-z0-9']+/g) ?? [];
    const sentences = Math.max(1, plain.split(/[.!?]+/).filter((s) => s.trim().length > 0).length);
    let syllables = 0;
    const freq = new Map<string, number>();

    for (const w of words) {
      syllables += countSyllables(w);
      const lower = w.toLowerCase();
      if (lower.length >= 3 && !STOPWORDS.has(lower)) {
        freq.set(lower, (freq.get(lower) ?? 0) + 1);
      }
    }

    const totalWords = Math.max(1, words.length);
    const wordsPerSentence = words.length / sentences;
    const syllablesPerWord = syllables / totalWords;
    const fleschEase = words.length > 0
      ? Math.round(206.835 - 1.015 * wordsPerSentence - 84.6 * syllablesPerWord)
      : 100;
    const fkGrade = words.length > 0
      ? Math.max(0, +(0.39 * wordsPerSentence + 11.8 * syllablesPerWord - 15.59).toFixed(1))
      : 0;

    const topWords = Array.from(freq.entries())
      .sort((a, b) => b[1] - a[1])
      .slice(0, 12);

    return {
      sentences: words.length > 0 ? sentences : 0,
      fleschEase: Math.max(0, Math.min(100, fleschEase)),
      fkGrade,
      avgSentenceLen: words.length > 0 ? +wordsPerSentence.toFixed(1) : 0,
      topWords,
    };
  });

  const docProgress = $derived(
    $settings.docWordGoal > 0 ? Math.min(1, wordCount / $settings.docWordGoal) : 0
  );
  const ringCircumference = 2 * Math.PI * 24;

  function formatTimer(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = sec % 60;
    return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="ws-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="ws-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Writing Goals, Timer & Readability" aria-modal="true">
    <div class="ws-header">
      <h2>Writing Goals, Timer & Readability</h2>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    <div class="ws-body">
      <section class="card">
        <h3>Document Word Goal</h3>
        <div class="goal-row">
          <svg width="64" height="64" viewBox="0 0 64 64">
            <circle cx="32" cy="32" r="24" fill="none" stroke="var(--color-border)" stroke-width="6" />
            <circle
              cx="32" cy="32" r="24" fill="none"
              stroke="var(--color-accent)" stroke-width="6"
              stroke-linecap="round"
              stroke-dasharray={ringCircumference}
              stroke-dashoffset={ringCircumference * (1 - docProgress)}
              transform="rotate(-90 32 32)"
            />
            <text x="32" y="36" text-anchor="middle" font-size="11" fill="var(--color-text)">
              {Math.round(docProgress * 100)}%
            </text>
          </svg>
          <div class="goal-fields">
            <div><strong>{wordCount}</strong> / {$settings.docWordGoal} words in document</div>
            <label>
              Doc target:
              <input
                type="number" min="50" step="50"
                value={$settings.docWordGoal}
                onchange={(e) => settings.update((s) => ({ ...s, docWordGoal: Math.max(50, parseInt((e.target as HTMLInputElement).value, 10) || 1000) }))}
              />
            </label>
          </div>
        </div>
      </section>

      <section class="card">
        <h3>Pomodoro Session Timer ({pomoMode === "work" ? "Focus 25m" : "Break 5m"})</h3>
        <div class="pomo-row">
          <span class="pomo-clock">{formatTimer(pomoSecondsLeft)}</span>
          {#if pomoRunning}
            <button type="button" onclick={() => onPausePomo?.()}>Pause</button>
          {:else}
            <button type="button" class="primary" onclick={() => onStartPomo?.("work")}>Start 25m</button>
            <button type="button" onclick={() => onStartPomo?.("break")}>Break 5m</button>
          {/if}
          <button type="button" onclick={() => onResetPomo?.()}>Reset</button>
        </div>
      </section>

      <section class="card">
        <h3>Readability & Sentence Stats</h3>
        <div class="stats-grid">
          <div><span class="stat-val">{analysis.fleschEase}</span><span class="stat-lbl">Flesch Ease</span></div>
          <div><span class="stat-val">{analysis.fkGrade}</span><span class="stat-lbl">Grade Level</span></div>
          <div><span class="stat-val">{analysis.sentences}</span><span class="stat-lbl">Sentences</span></div>
          <div><span class="stat-val">{analysis.avgSentenceLen}</span><span class="stat-lbl">Words / Sentence</span></div>
        </div>
      </section>

      <section class="card">
        <h3>Top Word Frequency</h3>
        {#if analysis.topWords.length === 0}
          <p class="muted">Type a few words to analyze frequency.</p>
        {:else}
          <div class="freq-cloud">
            {#each analysis.topWords as [word, count] (word)}
              <span class="freq-pill">{word} <strong>{count}</strong></span>
            {/each}
          </div>
        {/if}
      </section>
    </div>
  </div>
{/if}

<style>
  .ws-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .ws-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 560px; max-width: 94vw; max-height: 85vh;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; display: flex; flex-direction: column; overflow: hidden;
  }
  .ws-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .ws-header h2 { margin: 0; font-size: 15.5px; }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .ws-body { padding: 16px 18px; overflow-y: auto; display: flex; flex-direction: column; gap: 14px; }
  .card {
    padding: 12px 14px; border: 1px solid var(--color-border); border-radius: 8px; background: var(--color-surface-elevated);
  }
  .card h3 { margin: 0 0 10px; font-size: 12px; text-transform: uppercase; letter-spacing: 0.05em; color: var(--color-muted); }
  .goal-row { display: flex; align-items: center; gap: 16px; }
  .goal-fields { display: flex; flex-direction: column; gap: 6px; font-size: 13px; }
  .goal-fields input {
    width: 84px; margin-left: 6px; padding: 3px 6px; border: 1px solid var(--color-border);
    border-radius: 5px; background: var(--color-input-bg); color: var(--color-text);
  }
  .pomo-row { display: flex; align-items: center; gap: 8px; }
  .pomo-clock { font-family: var(--font-mono); font-size: 22px; font-weight: 700; margin-right: auto; }
  .pomo-row button {
    padding: 5px 12px; border: 1px solid var(--color-border); border-radius: 6px;
    background: var(--color-surface); color: var(--color-text); font-size: 12px; cursor: pointer;
  }
  .pomo-row button.primary { background: var(--color-accent); border-color: var(--color-accent); color: #fff; }
  .stats-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; text-align: center; }
  .stat-val { display: block; font-size: 18px; font-weight: 700; }
  .stat-lbl { font-size: 11px; color: var(--color-muted); }
  .freq-cloud { display: flex; flex-wrap: wrap; gap: 6px; }
  .freq-pill {
    padding: 3px 8px; border-radius: 999px; border: 1px solid var(--color-border);
    background: var(--color-surface); font-size: 12px;
  }
  .freq-pill strong { color: var(--color-accent); margin-left: 4px; }
  .muted { font-size: 12.5px; color: var(--color-muted); margin: 0; }
</style>
