import type { Extension } from "@codemirror/state";
import { Compartment, RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, ViewPlugin, type ViewUpdate } from "@codemirror/view";

let currentFocusScope: "paragraph" | "sentence" = "paragraph";

/**
 * Keeps the cursor line vertically centered while typing or navigating.
 */
export function typewriterExtension(enabled: boolean): Extension {
  if (!enabled) return [];

  let rafPending = false;

  return [
    EditorView.theme({
      ".cm-content": {
        paddingTop: "38vh",
        paddingBottom: "45vh",
      },
    }),
    EditorView.updateListener.of((update) => {
      if (!update.view.hasFocus) return;
      if (!update.selectionSet && !update.docChanged) return;
      if (rafPending) return;
      rafPending = true;
      const head = update.state.selection.main.head;
      requestAnimationFrame(() => {
        rafPending = false;
        try {
          update.view.dispatch({
            effects: EditorView.scrollIntoView(head, { y: "center" }),
          });
        } catch {
          // Ignore if view was destroyed before frame fired
        }
      });
    }),
  ];
}

function buildFocusDecorations(view: EditorView): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  const doc = view.state.doc;
  const head = view.state.selection.main.head;
  const cursorLine = doc.lineAt(head).number;

  if (currentFocusScope === "sentence") {
    const line = doc.line(cursorLine);
    const rel = head - line.from;
    const text = line.text;
    let start = rel;
    while (start > 0 && !/[.!?]\s/.test(text.slice(Math.max(0, start - 2), start))) {
      start--;
    }
    let end = rel;
    while (end < text.length && !/[.!?]/.test(text[end])) {
      end++;
    }
    if (end < text.length) end++;
    const from = line.from + start;
    const to = Math.max(from, line.from + end);
    if (from < to) {
      builder.add(from, to, Decoration.mark({ class: "cm-focus-sentence-active" }));
    } else {
      builder.add(line.from, line.from, Decoration.line({ class: "cm-focus-active" }));
    }
    return builder.finish();
  }

  // Expand to contiguous non-blank paragraph/block lines around the cursor
  let startLine = cursorLine;
  while (startLine > 1 && doc.line(startLine - 1).text.trim().length > 0) {
    startLine--;
  }
  let endLine = cursorLine;
  while (endLine < doc.lines && doc.line(endLine + 1).text.trim().length > 0) {
    endLine++;
  }

  const activeDeco = Decoration.line({ class: "cm-focus-active" });
  for (let ln = startLine; ln <= endLine; ln++) {
    const line = doc.line(ln);
    builder.add(line.from, line.from, activeDeco);
  }
  return builder.finish();
}

const focusModePlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildFocusDecorations(view);
    }
    update(update: ViewUpdate) {
      if (update.docChanged || update.selectionSet || update.viewportChanged) {
        this.decorations = buildFocusDecorations(update.view);
      }
    }
  },
  {
    decorations: (v) => v.decorations,
  }
);

/**
 * Dims paragraphs or sentences outside the active block around the cursor.
 */
export function focusModeExtension(enabled: boolean, scope: "paragraph" | "sentence" = "paragraph"): Extension {
  currentFocusScope = scope;
  if (!enabled) return [];

  if (scope === "sentence") {
    return [
      focusModePlugin,
      EditorView.theme({
        ".cm-line": {
          color: "color-mix(in srgb, var(--color-text) 36%, transparent)",
          transition: "color 140ms ease",
        },
        ".cm-focus-sentence-active": {
          color: "var(--color-text) !important",
        },
      }),
    ];
  }

  return [
    focusModePlugin,
    EditorView.theme({
      ".cm-line": {
        opacity: "0.34",
        transition: "opacity 140ms ease",
      },
      ".cm-line.cm-focus-active": {
        opacity: "1",
      },
    }),
  ];
}

export { Compartment };
