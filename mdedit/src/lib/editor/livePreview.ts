import type { Extension } from "@codemirror/state";
import { RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, ViewPlugin, type ViewUpdate } from "@codemirror/view";

function buildLivePreviewDecorations(view: EditorView): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  const doc = view.state.doc;
  const activeLine = doc.lineAt(view.state.selection.main.head).number;
  const decos: { from: number; to: number; deco: Decoration }[] = [];

  for (const { from, to } of view.visibleRanges) {
    const startLn = doc.lineAt(from).number;
    const endLn = doc.lineAt(to).number;
    let inFence = false;

    for (let ln = startLn; ln <= endLn; ln++) {
      const line = doc.line(ln);
      const text = line.text;
      if (text.trimStart().startsWith("```") || text.trimStart().startsWith("~~~")) {
        inFence = !inFence;
        continue;
      }
      if (inFence || ln === activeLine) continue;

      // Heading prefix `# `, `## `, `### `
      const hMatch = text.match(/^(\s*#{1,6}\s+)/);
      if (hMatch) {
        const level = Math.min(3, hMatch[1].trim().length);
        decos.push({ from: line.from, to: line.from + hMatch[1].length, deco: Decoration.replace({}) });
        decos.push({
          from: line.from + hMatch[1].length,
          to: line.to,
          deco: Decoration.mark({ class: `cm-lp-h${level}` }),
        });
        continue;
      }

      // Bold **text**
      for (const m of text.matchAll(/\*\*([^*\n]+)\*\*/g)) {
        if (m.index === undefined) continue;
        const s = line.from + m.index;
        const e = s + m[0].length;
        decos.push({ from: s, to: s + 2, deco: Decoration.replace({}) });
        decos.push({ from: s + 2, to: e - 2, deco: Decoration.mark({ class: "cm-lp-strong" }) });
        decos.push({ from: e - 2, to: e, deco: Decoration.replace({}) });
      }

      // Inline code `code`
      for (const m of text.matchAll(/`([^`\n]+)`/g)) {
        if (m.index === undefined) continue;
        const s = line.from + m.index;
        const e = s + m[0].length;
        decos.push({ from: s, to: s + 1, deco: Decoration.replace({}) });
        decos.push({ from: s + 1, to: e - 1, deco: Decoration.mark({ class: "cm-lp-code" }) });
        decos.push({ from: e - 1, to: e, deco: Decoration.replace({}) });
      }
    }
  }

  decos.sort((a, b) => a.from - b.from || a.to - b.to);
  let lastTo = -1;
  for (const d of decos) {
    if (d.from < lastTo) continue;
    builder.add(d.from, d.to, d.deco);
    if (d.to > lastTo && d.deco.spec?.widget === undefined) {
      lastTo = d.from === d.to ? lastTo : d.to;
    }
  }
  return builder.finish();
}

const livePreviewPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildLivePreviewDecorations(view);
    }
    update(update: ViewUpdate) {
      if (update.docChanged || update.selectionSet || update.viewportChanged) {
        this.decorations = buildLivePreviewDecorations(update.view);
      }
    }
  },
  {
    decorations: (v) => v.decorations,
  }
);

/**
 * WYSIWYG-lite live preview: hides raw Markdown delimiters on non-active lines.
 */
export function livePreviewExtension(enabled: boolean): Extension {
  if (!enabled) return [];
  return [
    livePreviewPlugin,
    EditorView.theme({
      ".cm-lp-h1": { fontSize: "1.45em", fontWeight: "700" },
      ".cm-lp-h2": { fontSize: "1.25em", fontWeight: "700" },
      ".cm-lp-h3": { fontSize: "1.12em", fontWeight: "600" },
      ".cm-lp-strong": { fontWeight: "700" },
      ".cm-lp-code": {
        backgroundColor: "var(--color-code-bg)",
        padding: "1px 4px",
        borderRadius: "4px",
      },
    }),
  ];
}
