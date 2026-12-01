import { keymap } from "@codemirror/view";
import type { KeyBinding } from "@codemirror/view";
import { type EditorState, type Transaction } from "@codemirror/state";

/**
 * When Enter is pressed inside a list item, continue the list.
 * When the new item would be empty (double Enter), end the list.
 */
function continueList({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }): boolean {
  const range = state.selection.main;
  if (!range.empty) return false;

  const line = state.doc.lineAt(range.head);
  const text = line.text;

  // Unordered list: "- ", "* ", "+ "
  const ulMatch = text.match(/^(\s*)([-*+])\s+(.*)/);
  // Ordered list: "1. ", "2. "
  const olMatch = text.match(/^(\s*)(\d+)\.\s+(.*)/);
  // Task list: "- [ ] " or "- [x] "
  const taskMatch = text.match(/^(\s*)([-*+])\s+\[([ x])\]\s+(.*)/);

  if (taskMatch) {
    const [, indent, marker, , content] = taskMatch;
    if (!content) {
      // Empty task item → end list
      dispatch(state.update({
        changes: { from: line.from, to: line.to, insert: "" },
        selection: { anchor: line.from },
      }));
      return true;
    }
    const insert = `\n${indent}${marker} [ ] `;
    dispatch(state.update({
      changes: { from: range.head, insert },
      selection: { anchor: range.head + insert.length },
      scrollIntoView: true,
    }));
    return true;
  }

  if (ulMatch) {
    const [, indent, marker, content] = ulMatch;
    if (!content) {
      dispatch(state.update({
        changes: { from: line.from, to: line.to, insert: "" },
        selection: { anchor: line.from },
      }));
      return true;
    }
    const insert = `\n${indent}${marker} `;
    dispatch(state.update({
      changes: { from: range.head, insert },
      selection: { anchor: range.head + insert.length },
      scrollIntoView: true,
    }));
    return true;
  }

  if (olMatch) {
    const [, indent, num, content] = olMatch;
    if (!content) {
      dispatch(state.update({
        changes: { from: line.from, to: line.to, insert: "" },
        selection: { anchor: line.from },
      }));
      return true;
    }
    const nextNum = parseInt(num, 10) + 1;
    const insert = `\n${indent}${nextNum}. `;
    dispatch(state.update({
      changes: { from: range.head, insert },
      selection: { anchor: range.head + insert.length },
      scrollIntoView: true,
    }));
    return true;
  }

  return false;
}

/**
 * Tab inside a table cell moves to the next cell.
 * If at the last cell of a row, adds a new row.
 */
function tableTabHandler({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }): boolean {
  const range = state.selection.main;
  const line = state.doc.lineAt(range.head);
  const text = line.text;

  // Only act inside a table row
  if (!text.trim().startsWith("|")) return false;

  // Find the next | after the cursor
  const afterCursor = text.slice(range.head - line.from);
  const pipeIdx = afterCursor.indexOf("|");

  if (pipeIdx >= 0) {
    // Move to after the next pipe + space
    const newPos = range.head + pipeIdx + 1;
    // Skip a space if present
    const ch = state.doc.sliceString(newPos, newPos + 1);
    dispatch(state.update({
      selection: { anchor: newPos + (ch === " " ? 1 : 0) },
      scrollIntoView: true,
    }));
    return true;
  }

  // End of row — append a new row
  const cells = text.split("|").filter((_, i) => i > 0 && i < text.split("|").length - 1);
  const newRow = "\n| " + cells.map(() => "   ").join(" | ") + " |";
  dispatch(state.update({
    changes: { from: line.to, insert: newRow },
    selection: { anchor: line.to + 3 },
    scrollIntoView: true,
  }));
  return true;
}

export const listContinuationKeymap: KeyBinding[] = [
  { key: "Enter", run: continueList },
  { key: "Tab", run: tableTabHandler },
];
