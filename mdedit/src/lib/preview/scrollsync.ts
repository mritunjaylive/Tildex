/**
 * Scroll synchronisation between the editor and preview panes.
 */

import type { EditorView } from "@codemirror/view";

let rafId: number | null = null;

/**
 * Throttled scroll sync — only runs once per animation frame.
 */
export function syncEditorToPreview(
  editorView: EditorView,
  previewEl: HTMLElement
): void {
  if (rafId !== null) return;
  rafId = requestAnimationFrame(() => {
    rafId = null;
    doSync(editorView, previewEl);
  });
}

function doSync(editorView: EditorView, previewEl: HTMLElement): void {
  const rect = editorView.scrollDOM.getBoundingClientRect();
  const topPos = editorView.posAtCoords({ x: rect.left, y: rect.top + 4 });
  if (topPos == null) return;

  const topLine = editorView.state.doc.lineAt(topPos).number; // 1-indexed
  scrollPreviewToSourceLine(topLine - 1, previewEl); // our blocks use 0-indexed lines
}

/**
 * Scroll the preview to the block that covers `lineNumber` (0-indexed).
 */
export function scrollPreviewToSourceLine(
  lineNumber: number,
  previewEl: HTMLElement
): void {
  const sections = previewEl.querySelectorAll<HTMLElement>("[data-block-index]");
  if (sections.length === 0) return;

  let bestEl: HTMLElement | null = null;
  let bestDist = Infinity;

  for (const el of sections) {
    const start = parseInt(el.dataset.lineStart ?? "0", 10);
    const end = parseInt(el.dataset.lineEnd ?? "0", 10);

    if (lineNumber >= start && lineNumber <= end) {
      bestEl = el;
      break;
    }
    const dist = Math.min(Math.abs(lineNumber - start), Math.abs(lineNumber - end));
    if (dist < bestDist) {
      bestDist = dist;
      bestEl = el;
    }
  }

  if (bestEl) {
    const elTop = bestEl.offsetTop;
    previewEl.scrollTo({ top: elTop - 24, behavior: "smooth" });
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
