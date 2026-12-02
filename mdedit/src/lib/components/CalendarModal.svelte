<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { workspaceIndex } from "../stores/workspaceIndex";

  interface Props {
    visible?: boolean;
    onclose?: () => void;
    onopenDaily?: (dateIso: string) => void;
  }

  let { visible = false, onclose, onopenDaily }: Props = $props();
  const now = new Date();
  let viewYear = $state(now.getFullYear());
  let viewMonth = $state(now.getMonth()); // 0..11

  const MONTHS = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
  ];

  const existingDates = $derived.by(() => {
    const set = new Set<string>();
    for (const n of $workspaceIndex.notes) {
      const m = n.name.match(/^(\d{4}-\d{2}-\d{2})$/);
      if (m) set.add(m[1]);
    }
    return set;
  });

  const calendarCells = $derived.by(() => {
    const firstDay = new Date(viewYear, viewMonth, 1).getDay();
    const daysInMonth = new Date(viewYear, viewMonth + 1, 0).getDate();
    const cells: { day: number | null; iso: string }[] = [];
    for (let i = 0; i < firstDay; i++) cells.push({ day: null, iso: "" });
    for (let d = 1; d <= daysInMonth; d++) {
      const iso = `${viewYear}-${String(viewMonth + 1).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
      cells.push({ day: d, iso });
    }
    return cells;
  });

  const todayIso = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(now.getDate()).padStart(2, "0")}`;

  function prevMonth() {
    if (viewMonth === 0) { viewMonth = 11; viewYear--; }
    else viewMonth--;
  }

  function nextMonth() {
    if (viewMonth === 11) { viewMonth = 0; viewYear++; }
    else viewMonth++;
  }
</script>

{#if visible}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="cal-backdrop" transition:fade={{ duration: 120 }} onclick={onclose}></div>
  <div class="cal-dialog" transition:fly={{ y: -12, duration: 150 }} role="dialog" aria-label="Daily Notes Calendar" aria-modal="true">
    <div class="cal-header">
      <div>
        <h2>Daily Notes & Calendar</h2>
        <p class="cal-sub">Click any date to open or create <code>daily/YYYY-MM-DD.md</code></p>
      </div>
      <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
    </div>

    <div class="cal-nav">
      <button type="button" onclick={prevMonth} aria-label="Previous month">‹</button>
      <strong>{MONTHS[viewMonth]} {viewYear}</strong>
      <button type="button" onclick={nextMonth} aria-label="Next month">›</button>
      <button
        type="button"
        class="today-btn"
        onclick={() => { onopenDaily?.(todayIso); onclose?.(); }}
      >Open Today ({todayIso})</button>
    </div>

    <div class="cal-grid">
      {#each ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"] as wd (wd)}
        <div class="wd">{wd}</div>
      {/each}
      {#each calendarCells as cell, i (i)}
        {#if cell.day === null}
          <div class="blank"></div>
        {:else}
          <button
            type="button"
            class="day"
            class:today={cell.iso === todayIso}
            class:has-note={existingDates.has(cell.iso)}
            onclick={() => { onopenDaily?.(cell.iso); onclose?.(); }}
          >
            <span>{cell.day}</span>
            {#if existingDates.has(cell.iso)}
              <span class="dot"></span>
            {/if}
          </button>
        {/if}
      {/each}
    </div>
  </div>
{/if}

<style>
  .cal-backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.54); z-index: 260; }
  .cal-dialog {
    position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
    width: 440px; max-width: 94vw;
    background: var(--color-surface); color: var(--color-text);
    border: 1px solid var(--color-border); border-radius: 12px;
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.5);
    z-index: 261; overflow: hidden;
  }
  .cal-header {
    display: flex; justify-content: space-between; align-items: center;
    padding: 14px 18px; border-bottom: 1px solid var(--color-border); background: var(--color-surface-elevated);
  }
  .cal-header h2 { margin: 0; font-size: 15.5px; }
  .cal-sub { margin: 2px 0 0; font-size: 11.5px; color: var(--color-muted); }
  .close-btn { border: none; background: transparent; color: var(--color-muted); font-size: 20px; cursor: pointer; }
  .cal-nav {
    display: flex; align-items: center; gap: 8px; padding: 12px 18px;
  }
  .cal-nav strong { flex: 1; text-align: center; font-size: 14px; }
  .cal-nav button {
    border: 1px solid var(--color-border); background: var(--color-surface-elevated); color: var(--color-text);
    border-radius: 6px; padding: 4px 10px; cursor: pointer; font-size: 12px;
  }
  .today-btn { background: var(--color-accent-subtle) !important; color: var(--color-accent) !important; border-color: var(--color-accent) !important; }
  .cal-grid {
    display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px;
    padding: 0 18px 18px;
  }
  .wd { text-align: center; font-size: 11px; color: var(--color-muted); padding: 4px 0; font-weight: 600; }
  .day {
    position: relative; height: 40px;
    border: 1px solid var(--color-border-subtle); border-radius: 7px;
    background: var(--color-surface-elevated); color: var(--color-text);
    cursor: pointer; font-size: 12.5px; display: flex; flex-direction: column; align-items: center; justify-content: center;
  }
  .day:hover { border-color: var(--color-accent); background: var(--color-accent-subtle); }
  .day.today { border-color: var(--color-accent); font-weight: 700; }
  .dot { width: 5px; height: 5px; border-radius: 50%; background: var(--color-success); margin-top: 2px; }
</style>
