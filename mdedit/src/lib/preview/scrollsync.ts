/**
 * Bidirectional scroll synchronisation between the CodeMirror editor and preview panes.
 * Handles `display: contents` section wrappers by measuring actual child bounding boxes.
 */

import type { EditorView } from "@codemirror/view";

let editorRafId: number | null = null;
let previewRafId: number | null = null;
let activeLock: "editor" | "preview" | null = null;
let lockTimer: ReturnType<typeof setTimeout> | null = null;

function acquireLock(source: "editor" | "preview") {
  activeLock = source;
  if (lockTimer !== null) clearTimeout(lockTimer);
  lockTimer = setTimeout(() => {
    activeLock = null;
    lockTimer = null;
  }, 90);
}

function getSectionBounds(section: HTMLElement, previewEl: HTMLElement, previewRect: DOMRect): { top: number; bottom: number } {
  const children = section.children;
  if (children.length === 0) {
    const r = section.getBoundingClientRect();
    return {
      top: r.top - previewRect.top + previewEl.scrollTop,
      bottom: r.bottom - previewRect.top + previewEl.scrollTop,
    };
  }
  const firstRect = (children[0] as HTMLElement).getBoundingClientRect();
  const lastRect = (children[children.length - 1] as HTMLElement).getBoundingClientRect();
  return {
    top: firstRect.top - previewRect.top + previewEl.scrollTop,
    bottom: lastRect.bottom - previewRect.top + previewEl.scrollTop,
  };
}

/**
 * Throttled editor → preview scroll sync — runs at most once per animation frame.
 */
export function syncEditorToPreview(
  editorView: EditorView,
  previewEl: HTMLElement
): void {
  if (activeLock === "preview") return;
  if (editorRafId !== null) return;
  editorRafId = requestAnimationFrame(() => {
    editorRafId = null;
    if (activeLock === "preview") return;
    acquireLock("editor");
    doEditorToPreview(editorView, previewEl);
  });
}

/**
 * Throttled preview → editor scroll sync — runs at most once per animation frame.
 */
export function syncPreviewToEditor(
  previewEl: HTMLElement,
  editorView: EditorView
): void {
  if (activeLock === "editor") return;
  if (previewRafId !== null) return;
  previewRafId = requestAnimationFrame(() => {
    previewRafId = null;
    if (activeLock === "editor") return;
    acquireLock("preview");
    doPreviewToEditor(previewEl, editorView);
  });
}

function doEditorToPreview(editorView: EditorView, previewEl: HTMLElement): void {
  const scroller = editorView.scrollDOM;
  const maxEdScroll = scroller.scrollHeight - scroller.clientHeight;
  const maxPrevScroll = previewEl.scrollHeight - previewEl.clientHeight;
  if (maxPrevScroll <= 0) return;

  if (scroller.scrollTop <= 2) {
    previewEl.scrollTop = 0;
    return;
  }
  if (maxEdScroll > 0 && scroller.scrollTop >= maxEdScroll - 2) {
    previewEl.scrollTop = maxPrevScroll;
    return;
  }

  const block = editorView.lineBlockAtHeight(scroller.scrollTop + 6);
  const topLine = editorView.state.doc.lineAt(block.from).number - 1; // 0-indexed
  scrollPreviewToSourceLine(topLine, previewEl, false);
}

function doPreviewToEditor(previewEl: HTMLElement, editorView: EditorView): void {
  const scroller = editorView.scrollDOM;
  const maxPrevScroll = previewEl.scrollHeight - previewEl.clientHeight;
  const maxEdScroll = scroller.scrollHeight - scroller.clientHeight;
  if (maxEdScroll <= 0) return;

  if (previewEl.scrollTop <= 2) {
    scroller.scrollTop = 0;
    return;
  }
  if (maxPrevScroll > 0 && previewEl.scrollTop >= maxPrevScroll - 2) {
    scroller.scrollTop = maxEdScroll;
    return;
  }

  const sections = previewEl.querySelectorAll<HTMLElement>("[data-block-index]");
  if (sections.length === 0) {
    const ratio = maxPrevScroll > 0 ? previewEl.scrollTop / maxPrevScroll : 0;
    scroller.scrollTop = ratio * maxEdScroll;
    return;
  }

  const previewRect = previewEl.getBoundingClientRect();
  const targetY = previewEl.scrollTop + 16;

  let chosen: HTMLElement | null = null;
  let chosenFrac = 0;

  for (const sec of sections) {
    const { top, bottom } = getSectionBounds(sec, previewEl, previewRect);
    if (bottom >= targetY) {
      chosen = sec;
      const height = Math.max(1, bottom - top);
      chosenFrac = Math.min(1, Math.max(0, (targetY - top) / height));
      break;
    }
    chosen = sec;
  }

  if (!chosen) return;
  const start = parseInt(chosen.dataset.lineStart ?? "0", 10);
  const end = parseInt(chosen.dataset.lineEnd ?? String(start), 10);
  const line0 = Math.round(start + chosenFrac * Math.max(0, end - start));
  const totalLines = editorView.state.doc.lines;
  const line1 = Math.min(totalLines, Math.max(1, line0 + 1));
  const linePos = editorView.state.doc.line(line1).from;
  const topOffset = editorView.lineBlockAt(linePos).top;
  scroller.scrollTop = Math.max(0, topOffset - 8);
}

/**
 * Scroll the preview to the block that covers `lineNumber` (0-indexed).
 */
export function scrollPreviewToSourceLine(
  lineNumber: number,
  previewEl: HTMLElement,
  smooth = true
): void {
  const sections = previewEl.querySelectorAll<HTMLElement>("[data-block-index]");
  if (sections.length === 0) return;

  let bestEl: HTMLElement | null = null;
  let bestDist = Infinity;
  let exactMatch = false;

  for (const el of sections) {
    const start = parseInt(el.dataset.lineStart ?? "0", 10);
    const end = parseInt(el.dataset.lineEnd ?? "0", 10);

    if (lineNumber >= start && lineNumber <= end) {
      bestEl = el;
      exactMatch = true;
      break;
    }
    const dist = Math.min(Math.abs(lineNumber - start), Math.abs(lineNumber - end));
    if (dist < bestDist) {
      bestDist = dist;
      bestEl = el;
    }
  }

  if (bestEl) {
    const previewRect = previewEl.getBoundingClientRect();
    const { top, bottom } = getSectionBounds(bestEl, previewEl, previewRect);
    let targetTop = top;
    if (exactMatch) {
      const start = parseInt(bestEl.dataset.lineStart ?? "0", 10);
      const end = parseInt(bestEl.dataset.lineEnd ?? String(start), 10);
      const span = Math.max(1, end - start + 1);
      const frac = Math.min(1, Math.max(0, (lineNumber - start) / span));
      targetTop = top + frac * Math.max(0, bottom - top);
    }
    const desired = Math.max(0, targetTop - 16);
    if (smooth) {
      previewEl.scrollTo({ top: desired, behavior: "smooth" });
    } else {
      previewEl.scrollTop = desired;
    }
  }
}

/**
 * Handle a click on a preview element: find the nearest block and return
 * the source line number to jump to in the editor.
 */
export function getSourceLineFromClick(e: MouseEvent): number | null {
  const target = e.target as HTMLElement;
  const section = target.closest<HTMLElement>("[data-block-index]");
  if (!section) return null;

  const lineStart = parseInt(section.dataset.lineStart ?? "-1", 10);
  return lineStart >= 0 ? lineStart : null;
}
