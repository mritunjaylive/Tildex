<script lang="ts">
  import type { Tab } from "../stores/tabs";
  import ContextMenu, { type ContextMenuItem } from "./ContextMenu.svelte";

  interface Props {
    tabs?: Tab[];
    activeTabId?: string;
    onselectTab?: (detail: { id: string }) => void;
    oncloseTab?: (detail: { id: string }) => void;
    oncloseOtherTabs?: (detail: { id: string }) => void;
    oncloseSavedTabs?: () => void;
    oncopyPath?: (detail: { path: string }) => void;
    onrevealInExplorer?: (detail: { path: string }) => void;
    onnewTab?: () => void;
    onreorderTab?: (detail: { fromIndex: number; toIndex: number }) => void;
  }

  let {
    tabs = [],
    activeTabId = "",
    onselectTab,
    oncloseTab,
    oncloseOtherTabs,
    oncloseSavedTabs,
    oncopyPath,
    onrevealInExplorer,
    onnewTab,
    onreorderTab,
  }: Props = $props();

  let tabCtx = $state<{ x: number; y: number; tab: Tab } | null>(null);

  const tabCtxItems = $derived.by((): ContextMenuItem[] => {
    const t = tabCtx?.tab;
    if (!t) return [];
    const hasPath = Boolean(t.filePath);
    return [
      { id: "close", label: "Close", shortcut: "Ctrl+W", icon: "close", action: () => oncloseTab?.({ id: t.id }) },
      { id: "close-others", label: "Close Others", icon: "close-others", disabled: tabs.length <= 1, action: () => oncloseOtherTabs?.({ id: t.id }) },
      { id: "close-saved", label: "Close Saved", icon: "close-saved", disabled: !tabs.some((x) => !x.isDirty), action: () => oncloseSavedTabs?.() },
      { divider: true },
      { id: "copy-path", label: "Copy File Path", icon: "path", disabled: !hasPath, action: () => t.filePath && oncopyPath?.({ path: t.filePath }) },
      { id: "reveal", label: "Reveal in Explorer", icon: "folder", disabled: !hasPath, action: () => t.filePath && onrevealInExplorer?.({ path: t.filePath }) },
    ];
  });

  let draggedIdx: number | null = $state(null);
  let dragOverIdx: number | null = $state(null);

  function handleDragStart(e: DragEvent, index: number) {
    draggedIdx = index;
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", String(index));
    }
  }

  function handleDragOver(e: DragEvent, index: number) {
    if (draggedIdx === null) return;
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = "move";
    dragOverIdx = index;
  }

  function handleDrop(e: DragEvent, index: number) {
    if (draggedIdx === null) return;
    e.preventDefault();
    if (draggedIdx !== index) {
      onreorderTab?.({ fromIndex: draggedIdx, toIndex: index });
    }
    draggedIdx = null;
    dragOverIdx = null;
  }

  function handleDragEnd() {
    draggedIdx = null;
    dragOverIdx = null;
  }
</script>

<div class="tab-bar" role="tablist" aria-label="Open files">
  {#each tabs as tab, idx (tab.id)}
    <div
      role="tab"
      class="tab"
      class:active={tab.id === activeTabId}
      class:dirty={tab.isDirty}
      class:dragging={draggedIdx === idx}
      class:drag-over={dragOverIdx === idx && draggedIdx !== idx}
      aria-selected={tab.id === activeTabId}
      aria-label="{tab.title}{tab.isDirty ? ' (unsaved)' : ''}"
      tabindex="0"
      draggable="true"
      ondragstart={(e) => handleDragStart(e, idx)}
      ondragover={(e) => handleDragOver(e, idx)}
      ondrop={(e) => handleDrop(e, idx)}
      ondragend={handleDragEnd}
      onclick={() => onselectTab?.({ id: tab.id })}
      oncontextmenu={(e) => {
        e.preventDefault();
        e.stopPropagation();
        tabCtx = { x: e.clientX, y: e.clientY, tab };
      }}
      onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") onselectTab?.({ id: tab.id }); }}
    >
      <span class="tab-title">{tab.title}</span>
      {#if tab.isDirty}
        <span class="tab-dirty-dot" aria-hidden="true">●</span>
      {/if}
      <button
        class="tab-close"
        aria-label="Close {tab.title}"
        onclick={(e) => {
          e.stopPropagation();
          oncloseTab?.({ id: tab.id });
        }}
      >×</button>
    </div>
  {/each}

  <button
    class="new-tab-btn"
    aria-label="New tab"
    title="New tab (Ctrl+T)"
    onclick={() => onnewTab?.()}
  >+</button>
</div>

<ContextMenu
  visible={tabCtx !== null}
  x={tabCtx?.x ?? 0}
  y={tabCtx?.y ?? 0}
  items={tabCtxItems}
  onclose={() => { tabCtx = null; }}
/>

<style>
  .tab-bar {
    display: flex;
    align-items: stretch;
    background: var(--color-tabbar-bg);
    border-bottom: 1px solid var(--color-border);
    overflow-x: auto;
    flex-shrink: 0;
    user-select: none;
    height: var(--ui-tab-height, 36px);
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 10px 0 12px;
    background: transparent;
    border: none;
    border-right: 1px solid var(--color-border-subtle);
    border-top: 2px solid transparent;
    cursor: pointer;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--color-tab-text);
    white-space: nowrap;
    max-width: 196px;
    min-width: 96px;
    position: relative;
    transition: background 0.12s, color 0.12s;
    user-select: none;
    outline: none;
  }

  .tab:hover {
    background: var(--color-tab-hover);
    color: var(--color-tab-active-text);
  }

  .tab.active {
    background: var(--color-tab-active-bg);
    color: var(--color-tab-active-text);
    border-top: 2px solid var(--color-accent);
  }

  .tab.dragging {
    opacity: 0.45;
  }

  .tab.drag-over {
    box-shadow: inset 2px 0 0 var(--color-accent);
  }

  .tab-title {
    overflow: hidden;
    text-overflow: ellipsis;
    flex: 1;
  }

  .tab-dirty-dot {
    color: var(--color-dirty);
    font-size: 8px;
    line-height: 1;
  }

  .tab-close {
    background: none;
    border: none;
    padding: 2px 4px;
    cursor: pointer;
    font-size: 14px;
    color: var(--color-muted);
    opacity: 0;
    border-radius: 4px;
    line-height: 1;
    transition: opacity 0.12s, background 0.12s, color 0.12s;
  }

  .tab:hover .tab-close,
  .tab.active .tab-close,
  .tab-close:focus {
    opacity: 0.75;
  }

  .tab-close:hover {
    opacity: 1 !important;
    color: var(--color-text);
    background: var(--color-toolbar-hover);
  }

  .new-tab-btn {
    padding: 0 12px;
    background: transparent;
    border: none;
    cursor: pointer;
    font-size: 16px;
    color: var(--color-tab-text);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.12s, color 0.12s;
  }

  .new-tab-btn:hover {
    background: var(--color-tab-hover);
    color: var(--color-tab-active-text);
  }
</style>
