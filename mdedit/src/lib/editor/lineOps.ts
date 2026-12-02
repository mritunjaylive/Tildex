import { EditorSelection } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import {
  moveLineUp as cmMoveLineUp,
  moveLineDown as cmMoveLineDown,
  copyLineDown as cmCopyLineDown,
  deleteLine as cmDeleteLine,
} from "@codemirror/commands";

export function moveLineUpCmd(view: EditorView): boolean {
  return cmMoveLineUp(view);
}

export function moveLineDownCmd(view: EditorView): boolean {
  return cmMoveLineDown(view);
}

export function duplicateLineCmd(view: EditorView): boolean {
  return cmCopyLineDown(view);
}

export function deleteLineCmd(view: EditorView): boolean {
  return cmDeleteLine(view);
}

export function joinLinesCmd(view: EditorView): boolean {
  const doc = view.state.doc;
  const sel = view.state.selection.main;
  const startLine = doc.lineAt(sel.from).number;
  let endLine = doc.lineAt(sel.to).number;
  if (startLine === endLine && endLine < doc.lines) {
    endLine++;
  }
  if (startLine >= endLine) return false;

  const from = doc.line(startLine).from;
  const to = doc.line(endLine).to;
  const parts: string[] = [];
  for (let ln = startLine; ln <= endLine; ln++) {
    const t = doc.line(ln).text.trim();
    if (t) parts.push(t);
  }
  const joined = parts.join(" ");
  view.dispatch({
    changes: { from, to, insert: joined },
    selection: EditorSelection.cursor(from + joined.length),
    scrollIntoView: true,
  });
  return true;
}

export function sortSelectedLinesAsc(view: EditorView): boolean {
  const doc = view.state.doc;
  const sel = view.state.selection.main;
  const startLine = doc.lineAt(sel.from).number;
  const endLine = sel.empty ? doc.lines : doc.lineAt(sel.to).number;
  const first = sel.empty ? 1 : startLine;
  if (first >= endLine) return false;

  const from = doc.line(first).from;
  const to = doc.line(endLine).to;
  const lines: string[] = [];
  for (let ln = first; ln <= endLine; ln++) {
    lines.push(doc.line(ln).text);
  }
  lines.sort((a, b) => a.localeCompare(b));
  const insert = lines.join("\n");
  view.dispatch({
    changes: { from, to, insert },
    selection: { anchor: from, head: from + insert.length },
    scrollIntoView: true,
  });
  return true;
}
