import type { KeyBinding } from "@codemirror/view";
import { EditorSelection, type EditorState, type Transaction } from "@codemirror/state";

// ─── Inline formatting helpers ───────────────────────────────────────────────

function wrapSelection(marker: string) {
  return ({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }) => {
    const changes = state.changeByRange((range) => {
      const selected = state.sliceDoc(range.from, range.to);
      if (selected.startsWith(marker) && selected.endsWith(marker) && selected.length >= marker.length * 2) {
        const unwrapped = selected.slice(marker.length, -marker.length);
        return {
          range: EditorSelection.range(range.from, range.from + unwrapped.length),
          changes: {
            from: range.from,
            to: range.to,
            insert: unwrapped,
          },
        };
      }
      const wrapped = `${marker}${selected}${marker}`;
      return {
        range: EditorSelection.range(range.from + marker.length, range.from + marker.length + selected.length),
        changes: {
          from: range.from,
          to: range.to,
          insert: wrapped,
        },
      };
    });
    dispatch(state.update(changes, { scrollIntoView: true, userEvent: "format" }));
    return true;
  };
}

function insertLink({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }) {
  const changes = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    const text = selected || "link text";
    const insert = `[${text}](url)`;
    const urlStart = range.from + text.length + 3;
    return {
      range: EditorSelection.range(urlStart, urlStart + 3),
      changes: { from: range.from, to: range.to, insert },
    };
  });
  dispatch(state.update(changes, { scrollIntoView: true, userEvent: "format" }));
  return true;
}

// ─── Exported keymap ─────────────────────────────────────────────────────────

export const markdownKeymapExtension: KeyBinding[] = [
  { key: "Ctrl-b", run: wrapSelection("**") },
  { key: "Ctrl-i", run: wrapSelection("_") },
  { key: "Ctrl-k", run: insertLink },
];
