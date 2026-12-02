import type { Extension } from "@codemirror/state";
import { RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, ViewPlugin, type ViewUpdate } from "@codemirror/view";
import { get } from "svelte/store";
import { settings } from "../stores/settings";

const WORDY_PHRASES = /\b(in order to|at this point in time|very unique|due to the fact that)\b/gi;
const REPEATED_WORD = /\b([a-zA-Z]{2,})\s+\1\b/gi;
const DOUBLE_SPACE = /(\S) {2,}(\S)/g;

function buildGrammarDecorations(view: EditorView): DecorationSet {
  const builder = new RangeSetBuilder<Decoration>();
  const doc = view.state.doc;
  const dict = new Set(get(settings).customDictionary.map((w) => w.toLowerCase()));
  const ranges: { from: number; to: number; deco: Decoration }[] = [];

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
      if (inFence) continue;

      for (const m of text.matchAll(REPEATED_WORD)) {
        if (m.index === undefined) continue;
        if (dict.has(m[1].toLowerCase())) continue;
        ranges.push({
          from: line.from + m.index,
          to: line.from + m.index + m[0].length,
          deco: Decoration.mark({
            class: "cm-grammar-hint",
            attributes: { title: `Repeated word: "${m[1]}"` },
          }),
        });
      }

      for (const m of text.matchAll(WORDY_PHRASES)) {
        if (m.index === undefined) continue;
        ranges.push({
          from: line.from + m.index,
          to: line.from + m.index + m[0].length,
          deco: Decoration.mark({
            class: "cm-grammar-hint",
            attributes: { title: `Style suggestion: consider simplifying "${m[0]}"` },
          }),
        });
      }

      if (!text.trimStart().startsWith("|")) {
        for (const m of text.matchAll(DOUBLE_SPACE)) {
          if (m.index === undefined) continue;
          const spaceStart = line.from + m.index + m[1].length;
          ranges.push({
            from: spaceStart,
            to: line.from + m.index + m[0].length - m[2].length,
            deco: Decoration.mark({
              class: "cm-grammar-hint",
              attributes: { title: "Multiple consecutive spaces" },
            }),
          });
        }
      }
    }
  }

  ranges.sort((a, b) => a.from - b.from || a.to - b.to);
  let lastTo = -1;
  for (const r of ranges) {
    if (r.from < lastTo) continue;
    builder.add(r.from, r.to, r.deco);
    lastTo = r.to;
  }
  return builder.finish();
}

const grammarPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = buildGrammarDecorations(view);
    }
    update(update: ViewUpdate) {
      if (update.docChanged || update.viewportChanged) {
        this.decorations = buildGrammarDecorations(update.view);
      }
    }
  },
  {
    decorations: (v) => v.decorations,
  }
);

/**
 * Lightweight grammar & style hint underlines in Markdown prose.
 */
export function grammarHintExtension(enabled: boolean): Extension {
  if (!enabled) return [];
  return [
    grammarPlugin,
    EditorView.theme({
      ".cm-grammar-hint": {
        textDecoration: "underline wavy #f59e0b",
        textUnderlineOffset: "3px",
      },
    }),
  ];
}
