import { EditorSelection, type ChangeSpec, type EditorState, type Transaction } from "@codemirror/state";

export interface EditorTarget {
  state: EditorState;
  dispatch: (tr: Transaction) => void;
}

export interface ActiveFormats {
  bold: boolean;
  italic: boolean;
  strikethrough: boolean;
  highlight: boolean;
  code: boolean;
  sup: boolean;
  sub: boolean;
  heading: 0 | 1 | 2 | 3;
  listType: "ul" | "ol" | "task" | null;
  quote: boolean;
}

export type InlineFormatType =
  | "bold"
  | "italic"
  | "strikethrough"
  | "highlight"
  | "code"
  | "sup"
  | "sub";

export type LineFormatType = "h1" | "h2" | "h3" | "ul" | "ol" | "task" | "quote";

interface InlineSpec {
  open: string;
  close: string;
  placeholder: string;
  altPairs?: Array<[string, string]>;
  repeatChar?: string;
  repeatParity?: "odd" | "double";
}

const INLINE_SPECS: Record<InlineFormatType, InlineSpec> = {
  bold: { open: "**", close: "**", placeholder: "bold text", repeatChar: "*", repeatParity: "double" },
  italic: {
    open: "_",
    close: "_",
    placeholder: "italic text",
    altPairs: [["*", "*"]],
    repeatChar: "*",
    repeatParity: "odd",
  },
  strikethrough: { open: "~~", close: "~~", placeholder: "text", repeatChar: "~", repeatParity: "double" },
  highlight: { open: "==", close: "==", placeholder: "highlight" },
  code: { open: "`", close: "`", placeholder: "code" },
  sup: { open: "^", close: "^", placeholder: "2" },
  sub: { open: "~", close: "~", placeholder: "2", repeatChar: "~", repeatParity: "odd" },
};

function countRunsBefore(docText: string, pos: number, ch: string): number {
  let n = 0;
  while (pos - 1 - n >= 0 && docText[pos - 1 - n] === ch) n++;
  return n;
}

function countRunsAfter(docText: string, pos: number, ch: string): number {
  let n = 0;
  while (pos + n < docText.length && docText[pos + n] === ch) n++;
  return n;
}

function countLeadingChar(text: string, ch: string): number {
  let n = 0;
  while (n < text.length && text[n] === ch) n++;
  return n;
}

function countTrailingChar(text: string, ch: string): number {
  let n = 0;
  while (n < text.length && text[text.length - 1 - n] === ch) n++;
  return n;
}

function matchesMarkerBoundary(
  state: EditorState,
  from: number,
  to: number,
  open: string,
  close: string,
  spec: InlineSpec
): boolean {
  if (from < open.length || to + close.length > state.doc.length) return false;
  if (state.sliceDoc(from - open.length, from) !== open) return false;
  if (state.sliceDoc(to, to + close.length) !== close) return false;

  if (spec.repeatChar && open === spec.repeatChar.repeat(open.length)) {
    const ch = spec.repeatChar;
    const line = state.doc.lineAt(from);
    if (line.from !== state.doc.lineAt(to).from) {
      // Fall back safely for multi-line slices
      const before = state.sliceDoc(Math.max(0, from - 4), from);
      const after = state.sliceDoc(to, Math.min(state.doc.length, to + 4));
      const bCount = countTrailingChar(before, ch);
      const aCount = countLeadingChar(after, ch);
      return spec.repeatParity === "odd"
        ? bCount % 2 === 1 && aCount % 2 === 1
        : bCount >= 2 && aCount >= 2;
    }
    const lineText = line.text;
    const bCount = countRunsBefore(lineText, from - line.from, ch);
    const aCount = countRunsAfter(lineText, to - line.from, ch);
    return spec.repeatParity === "odd"
      ? bCount % 2 === 1 && aCount % 2 === 1
      : bCount >= 2 && aCount >= 2;
  }

  return true;
}

function selectedIncludesMarker(
  selected: string,
  open: string,
  close: string,
  spec: InlineSpec
): boolean {
  if (selected.length < open.length + close.length) return false;
  if (!selected.startsWith(open) || !selected.endsWith(close)) return false;

  if (spec.repeatChar && open === spec.repeatChar.repeat(open.length)) {
    const ch = spec.repeatChar;
    const lead = countLeadingChar(selected, ch);
    const trail = countTrailingChar(selected, ch);
    return spec.repeatParity === "odd"
      ? lead % 2 === 1 && trail % 2 === 1
      : lead >= 2 && trail >= 2;
  }
  return true;
}

interface LineSpanMatch {
  start: number; // 0-based index in lineText (at start of open marker)
  end: number;   // 0-based index in lineText (after close marker)
  open: string;
  close: string;
}

/**
 * Find the tightest enclosing inline formatted span on `lineText` around `colOffset`.
 */
function findEnclosingSpanOnLine(
  lineText: string,
  colOffset: number,
  pairs: Array<[string, string]>,
  spec: InlineSpec
): LineSpanMatch | null {
  let best: LineSpanMatch | null = null;

  for (const [open, close] of pairs) {
    let i = 0;
    while (i + open.length + close.length <= lineText.length) {
      const start = lineText.indexOf(open, i);
      if (start === -1) break;

      if (spec.repeatChar && open === spec.repeatChar.repeat(open.length)) {
        const ch = spec.repeatChar;
        const runLen = countRunsAfter(lineText, start, ch);
        const validOpen = spec.repeatParity === "odd" ? runLen % 2 === 1 : runLen >= 2;
        if (!validOpen) {
          i = start + runLen;
          continue;
        }
      }

      let searchFrom = start + open.length + 1;
      let matchedEnd = -1;
      while (searchFrom + close.length <= lineText.length) {
        const endPos = lineText.indexOf(close, searchFrom);
        if (endPos === -1) break;

        if (spec.repeatChar && close === spec.repeatChar.repeat(close.length)) {
          const ch = spec.repeatChar;
          // Ensure we look at full run ending/starting around endPos
          const beforeRun = countRunsBefore(lineText, endPos, ch);
          if (beforeRun > 0) {
            searchFrom = endPos + 1;
            continue;
          }
          const runLen = countRunsAfter(lineText, endPos, ch);
          const validClose = spec.repeatParity === "odd" ? runLen % 2 === 1 : runLen >= 2;
          if (!validClose) {
            searchFrom = endPos + runLen;
            continue;
          }
          matchedEnd = endPos + (spec.repeatParity === "odd" ? 1 : 2);
          break;
        }

        matchedEnd = endPos + close.length;
        break;
      }

      if (matchedEnd !== -1) {
        if (start <= colOffset && colOffset <= matchedEnd) {
          const candidate: LineSpanMatch = { start, end: matchedEnd, open, close };
          if (!best || candidate.end - candidate.start < best.end - best.start) {
            best = candidate;
          }
        }
        i = matchedEnd;
      } else {
        i = start + open.length;
      }
    }
  }

  return best;
}

/**
 * Toggle inline Markdown markers (`**`, `_`/`*`, `~~`, `==`, `` ` ``, `^`, `~`).
 * Works identically for toolbar buttons, SelectionToolbar, and keyboard shortcuts.
 */
export function toggleInlineWrap(
  target: EditorTarget,
  open: string,
  close: string,
  placeholder: string,
  options?: {
    altPairs?: Array<[string, string]>;
    repeatChar?: string;
    repeatParity?: "odd" | "double";
  }
): boolean {
  const { state, dispatch } = target;
  const spec: InlineSpec = {
    open,
    close,
    placeholder,
    altPairs: options?.altPairs,
    repeatChar: options?.repeatChar,
    repeatParity: options?.repeatParity,
  };
  const allPairs: Array<[string, string]> = [[open, close], ...(spec.altPairs ?? [])];

  const trSpec = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);

    // Case 1: Selection itself starts with open and ends with close
    if (!range.empty) {
      for (const [o, c] of allPairs) {
        if (selectedIncludesMarker(selected, o, c, spec)) {
          const unwrapped = selected.slice(o.length, selected.length - c.length);
          return {
            range: EditorSelection.range(range.from, range.from + unwrapped.length),
            changes: { from: range.from, to: range.to, insert: unwrapped },
          };
        }
      }

      // Case 2: Markers sit immediately outside the selection
      for (const [o, c] of allPairs) {
        if (matchesMarkerBoundary(state, range.from, range.to, o, c, spec)) {
          return {
            range: EditorSelection.range(range.from - o.length, range.to - o.length),
            changes: [
              { from: range.from - o.length, to: range.from, insert: "" },
              { from: range.to, to: range.to + c.length, insert: "" },
            ],
          };
        }
      }

      // Otherwise wrap selection with primary markers, keeping inner text selected
      const wrapped = `${open}${selected}${close}`;
      return {
        range: EditorSelection.range(range.from + open.length, range.from + open.length + selected.length),
        changes: { from: range.from, to: range.to, insert: wrapped },
      };
    }

    // Case 3 (empty selection): Check if cursor sits inside an existing formatted span on this line
    const line = state.doc.lineAt(range.from);
    const colOffset = range.from - line.from;
    const span = findEnclosingSpanOnLine(line.text, colOffset, allPairs, spec);
    if (span) {
      const absStart = line.from + span.start;
      const absEnd = line.from + span.end;
      const newCursor = Math.max(
        absStart,
        Math.min(range.from - span.open.length, absEnd - span.open.length - span.close.length)
      );
      return {
        range: EditorSelection.cursor(newCursor),
        changes: [
          { from: absStart, to: absStart + span.open.length, insert: "" },
          { from: absEnd - span.close.length, to: absEnd, insert: "" },
        ],
      };
    }

    // Empty selection outside markers: insert open + placeholder + close and select placeholder
    const insert = `${open}${placeholder}${close}`;
    return {
      range: EditorSelection.range(
        range.from + open.length,
        range.from + open.length + placeholder.length
      ),
      changes: { from: range.from, to: range.to, insert },
    };
  });

  dispatch(state.update(trSpec, { scrollIntoView: true, userEvent: "format" }));
  return true;
}

const HEADING_ANY_RE = /^(\s*)#{1,6}\s+/;
const QUOTE_RE = /^(\s*)>\s?/;
const TASK_RE = /^(\s*)(?:[-*+]|\d+\.)\s+\[[ xX]\](?:\s+|$)/;
const UL_RE = /^(\s*)[-*+]\s+/;
const OL_RE = /^(\s*)\d+\.\s+/;

function matchesLineTarget(lineText: string, type: LineFormatType): RegExpMatchArray | null {
  switch (type) {
    case "h1":
      return lineText.match(/^(\s*)#\s+/);
    case "h2":
      return lineText.match(/^(\s*)##\s+/);
    case "h3":
      return lineText.match(/^(\s*)###\s+/);
    case "quote":
      return lineText.match(QUOTE_RE);
    case "task":
      return lineText.match(TASK_RE);
    case "ul":
      return TASK_RE.test(lineText) ? null : lineText.match(UL_RE);
    case "ol":
      return TASK_RE.test(lineText) ? null : lineText.match(OL_RE);
  }
}

function getLinePrefixString(type: LineFormatType, olIndex: number): string {
  switch (type) {
    case "h1":
      return "# ";
    case "h2":
      return "## ";
    case "h3":
      return "### ";
    case "ul":
      return "- ";
    case "ol":
      return `${olIndex}. `;
    case "task":
      return "- [ ] ";
    case "quote":
      return "> ";
  }
}

/**
 * Toggle or replace a Markdown line prefix (`# `, `## `, `### `, `- `, `1. `, `- [ ] `, `> `)
 * across every line touched by the primary selection.
 */
export function toggleLinePrefix(target: EditorTarget, type: LineFormatType): boolean {
  const { state, dispatch } = target;
  const doc = state.doc;
  const range = state.selection.main;

  const startLineNum = doc.lineAt(range.from).number;
  let endLineNum = doc.lineAt(range.to).number;
  if (!range.empty && doc.lineAt(range.to).from === range.to && endLineNum > startLineNum) {
    endLineNum -= 1;
  }

  const lines: Array<{ number: number; from: number; to: number; text: string }> = [];
  for (let ln = startLineNum; ln <= endLineNum; ln++) {
    const l = doc.line(ln);
    lines.push({ number: ln, from: l.from, to: l.to, text: l.text });
  }

  const allAlreadyTarget = lines.every((l) => matchesLineTarget(l.text, type) !== null);
  const changes: ChangeSpec[] = [];
  let deltaAnchor = 0;
  let totalDelta = 0;

  for (let idx = 0; idx < lines.length; idx++) {
    const line = lines[idx];
    let change: ChangeSpec | null = null;
    let lineDelta = 0;
    let removedOrReplacedAt = line.from;

    if (allAlreadyTarget) {
      const m = matchesLineTarget(line.text, type)!;
      const indentLen = m[1].length;
      const prefixLen = m[0].length - indentLen;
      removedOrReplacedAt = line.from + indentLen;
      change = { from: line.from + indentLen, to: line.from + m[0].length, insert: "" };
      lineDelta = -prefixLen;
    } else if (type === "h1" || type === "h2" || type === "h3") {
      const targetPrefix = getLinePrefixString(type, 1);
      const existing = line.text.match(HEADING_ANY_RE);
      if (existing) {
        const indentLen = existing[1].length;
        removedOrReplacedAt = line.from + indentLen;
        change = { from: line.from + indentLen, to: line.from + existing[0].length, insert: targetPrefix };
        lineDelta = targetPrefix.length - (existing[0].length - indentLen);
      } else {
        const indentLen = line.text.match(/^(\s*)/)?.[1].length ?? 0;
        removedOrReplacedAt = line.from + indentLen;
        change = { from: line.from + indentLen, to: line.from + indentLen, insert: targetPrefix };
        lineDelta = targetPrefix.length;
      }
    } else if (type === "quote") {
      if (!QUOTE_RE.test(line.text)) {
        const indentLen = line.text.match(/^(\s*)/)?.[1].length ?? 0;
        removedOrReplacedAt = line.from + indentLen;
        change = { from: line.from + indentLen, to: line.from + indentLen, insert: "> " };
        lineDelta = 2;
      }
    } else {
      // ul / ol / task
      const targetPrefix = getLinePrefixString(type, idx + 1);
      const existing =
        line.text.match(TASK_RE) ?? line.text.match(UL_RE) ?? line.text.match(OL_RE);
      if (existing) {
        const indentLen = existing[1].length;
        removedOrReplacedAt = line.from + indentLen;
        change = { from: line.from + indentLen, to: line.from + existing[0].length, insert: targetPrefix };
        lineDelta = targetPrefix.length - (existing[0].length - indentLen);
      } else {
        const indentLen = line.text.match(/^(\s*)/)?.[1].length ?? 0;
        removedOrReplacedAt = line.from + indentLen;
        change = { from: line.from + indentLen, to: line.from + indentLen, insert: targetPrefix };
        lineDelta = targetPrefix.length;
      }
    }

    if (change) {
      changes.push(change);
      if (idx === 0) {
        if (range.from >= removedOrReplacedAt) {
          deltaAnchor = lineDelta;
        }
      }
      totalDelta += lineDelta;
    }
  }

  if (changes.length === 0) return false;

  const firstLine = lines[0];
  const nextFrom = Math.max(firstLine.from, range.from + deltaAnchor);
  const nextTo = range.empty ? nextFrom : Math.max(nextFrom, range.to + totalDelta);

  dispatch(
    state.update({
      changes,
      selection: range.empty
        ? EditorSelection.cursor(nextFrom)
        : EditorSelection.range(nextFrom, nextTo),
      scrollIntoView: true,
      userEvent: "format",
    })
  );
  return true;
}

/**
 * Insert or wrap a Markdown link `[text](url)`, selecting `url` when wrapping existing text
 * or `link text` when empty so the user can edit immediately.
 */
export function applyLinkFormat(target: EditorTarget): boolean {
  const { state, dispatch } = target;
  const trSpec = state.changeByRange((range) => {
    const selected = state.sliceDoc(range.from, range.to);
    if (selected) {
      const insert = `[${selected}](url)`;
      const urlStart = range.from + selected.length + 3;
      return {
        range: EditorSelection.range(urlStart, urlStart + 3),
        changes: { from: range.from, to: range.to, insert },
      };
    }
    const placeholder = "link text";
    const insert = `[${placeholder}](url)`;
    return {
      range: EditorSelection.range(range.from + 1, range.from + 1 + placeholder.length),
      changes: { from: range.from, to: range.to, insert },
    };
  });
  dispatch(state.update(trSpec, { scrollIntoView: true, userEvent: "format" }));
  return true;
}

/**
 * Unified formatting dispatcher shared by Toolbar, SelectionToolbar, ContextMenu, and Keymaps.
 */
export function dispatchMarkdownFormat(target: EditorTarget, type: string): boolean {
  if (type in INLINE_SPECS) {
    const spec = INLINE_SPECS[type as InlineFormatType];
    return toggleInlineWrap(target, spec.open, spec.close, spec.placeholder, {
      altPairs: spec.altPairs,
      repeatChar: spec.repeatChar,
      repeatParity: spec.repeatParity,
    });
  }

  if (
    type === "h1" ||
    type === "h2" ||
    type === "h3" ||
    type === "ul" ||
    type === "ol" ||
    type === "task" ||
    type === "quote"
  ) {
    return toggleLinePrefix(target, type);
  }

  if (type === "link") {
    return applyLinkFormat(target);
  }

  const { state, dispatch } = target;
  const range = state.selection.main;
  const selected = state.sliceDoc(range.from, range.to);
  let insert = "";
  let selAnchorOffset: number | null = null;
  let selHeadOffset: number | null = null;

  switch (type) {
    case "image": {
      const alt = selected || "alt text";
      insert = `![${alt}](path/to/image.png)`;
      selAnchorOffset = alt.length + 4;
      selHeadOffset = insert.length - 1;
      break;
    }
    case "codeblock": {
      const body = selected || "";
      insert = `\`\`\`\n${body}\n\`\`\``;
      selAnchorOffset = 4;
      selHeadOffset = 4 + body.length;
      break;
    }
    case "table":
      insert = `\n| Column 1 | Column 2 |\n| --- | --- |\n| Cell 1 | Cell 2 |\n`;
      break;
    case "hr":
      insert = `\n---\n`;
      break;
    case "callout": {
      const body = selected || "Note body.";
      insert = `\n> [!NOTE]\n> ${body}\n`;
      selAnchorOffset = 13;
      selHeadOffset = 13 + body.length;
      break;
    }
    case "math": {
      const body = selected || "E = mc^2";
      insert = `\n$$\n${body}\n$$\n`;
      selAnchorOffset = 4;
      selHeadOffset = 4 + body.length;
      break;
    }
    case "mermaid":
      insert = `\n\`\`\`mermaid\nflowchart LR\n  A[Start] --> B[End]\n\`\`\`\n`;
      break;
    case "toc":
      insert = `\n[[TOC]]\n`;
      break;
    default:
      return false;
  }

  const selection =
    selAnchorOffset !== null && selHeadOffset !== null
      ? EditorSelection.range(range.from + selAnchorOffset, range.from + selHeadOffset)
      : EditorSelection.cursor(range.from + insert.length);

  dispatch(
    state.update({
      changes: { from: range.from, to: range.to, insert },
      selection,
      scrollIntoView: true,
      userEvent: "format",
    })
  );
  return true;
}

function isInlineActive(state: EditorState, type: InlineFormatType): boolean {
  const spec = INLINE_SPECS[type];
  const allPairs: Array<[string, string]> = [[spec.open, spec.close], ...(spec.altPairs ?? [])];
  const range = state.selection.main;
  const selected = range.empty ? "" : state.sliceDoc(range.from, range.to);

  if (!range.empty) {
    for (const [o, c] of allPairs) {
      if (selectedIncludesMarker(selected, o, c, spec)) return true;
      if (matchesMarkerBoundary(state, range.from, range.to, o, c, spec)) return true;
    }
    return false;
  }

  const line = state.doc.lineAt(range.from);
  return findEnclosingSpanOnLine(line.text, range.from - line.from, allPairs, spec) !== null;
}

/**
 * Inspect the current cursor/selection in `state` to determine active Markdown formats
 * for toolbar and floating selection-toolbar highlight states.
 */
export function detectActiveFormats(state: EditorState): ActiveFormats {
  const line = state.doc.lineAt(state.selection.main.head).text;

  let heading: 0 | 1 | 2 | 3 = 0;
  if (/^\s*#\s+/.test(line)) heading = 1;
  else if (/^\s*##\s+/.test(line)) heading = 2;
  else if (/^\s*###\s+/.test(line)) heading = 3;

  let listType: "ul" | "ol" | "task" | null = null;
  if (TASK_RE.test(line)) listType = "task";
  else if (UL_RE.test(line)) listType = "ul";
  else if (OL_RE.test(line)) listType = "ol";

  return {
    bold: isInlineActive(state, "bold"),
    italic: isInlineActive(state, "italic"),
    strikethrough: isInlineActive(state, "strikethrough"),
    highlight: isInlineActive(state, "highlight"),
    code: isInlineActive(state, "code"),
    sup: isInlineActive(state, "sup"),
    sub: isInlineActive(state, "sub"),
    heading,
    listType,
    quote: QUOTE_RE.test(line),
  };
}
