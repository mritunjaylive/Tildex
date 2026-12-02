import type { KeyBinding } from "@codemirror/view";
import { getIndentUnit } from "@codemirror/language";
import { type EditorState, type Transaction } from "@codemirror/state";

const LIST_LINE_RE = /^(\s*)([-*+]|\d+\.)\s/;

/**
 * When Enter is pressed inside a list item, continue the list.
 * When the new item would be empty (double Enter), end the list.
 */
function continueList({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }): boolean {
  const range = state.selection.main;
  if (!range.empty) return false;

  const line = state.doc.lineAt(range.head);
  const text = line.text;

  // Task list: "- [ ] " or "- [x] "
  const taskMatch = text.match(/^(\s*)([-*+])\s+\[([ xX])\]\s+(.*)/);
  // Unordered list: "- ", "* ", "+ "
  const ulMatch = text.match(/^(\s*)([-*+])\s+(.*)/);
  // Ordered list: "1. ", "2. "
  const olMatch = text.match(/^(\s*)(\d+)\.\s+(.*)/);

  if (taskMatch) {
    const [, indent, marker, , content] = taskMatch;
    if (!content) {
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
 * Tab inside a table cell moves to the next cell (or adds a row).
 * Tab inside a list item indents the list item by one indent unit.
 */
function tabHandler({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }): boolean {
  const range = state.selection.main;
  const line = state.doc.lineAt(range.head);
  const text = line.text;

  // Table cell navigation
  if (text.trim().startsWith("|")) {
    const afterCursor = text.slice(range.head - line.from);
    const pipeIdx = afterCursor.indexOf("|");

    if (pipeIdx >= 0) {
      const newPos = range.head + pipeIdx + 1;
      const ch = state.doc.sliceString(newPos, newPos + 1);
      dispatch(state.update({
        selection: { anchor: newPos + (ch === " " ? 1 : 0) },
        scrollIntoView: true,
      }));
      return true;
    }

    const cells = text.split("|").filter((_, i, arr) => i > 0 && i < arr.length - 1);
    const newRow = "\n| " + cells.map(() => "   ").join(" | ") + " |";
    dispatch(state.update({
      changes: { from: line.to, insert: newRow },
      selection: { anchor: line.to + 3 },
      scrollIntoView: true,
    }));
    return true;
  }

  // List item indent
  if (LIST_LINE_RE.test(text)) {
    const pad = " ".repeat(getIndentUnit(state));
    dispatch(state.update({
      changes: { from: line.from, insert: pad },
      selection: { anchor: range.head + pad.length },
      scrollIntoView: true,
    }));
    return true;
  }

  return false;
}

/**
 * Shift-Tab on a list item outdents it by up to one indent unit.
 */
function shiftTabHandler({ state, dispatch }: { state: EditorState; dispatch: (t: Transaction) => void }): boolean {
  const range = state.selection.main;
  const line = state.doc.lineAt(range.head);
  const text = line.text;

  if (!LIST_LINE_RE.test(text)) return false;

  const leadingSpaces = text.match(/^ */)?.[0].length ?? 0;
  if (leadingSpaces === 0) return true;

  const removeCount = Math.min(leadingSpaces, getIndentUnit(state));
  dispatch(state.update({
    changes: { from: line.from, to: line.from + removeCount, insert: "" },
    selection: { anchor: Math.max(line.from, range.head - removeCount) },
    scrollIntoView: true,
  }));
  return true;
}

export const listContinuationKeymap: KeyBinding[] = [
  { key: "Enter", run: continueList },
  { key: "Tab", run: tabHandler },
  { key: "Shift-Tab", run: shiftTabHandler },
];
