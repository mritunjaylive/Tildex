import type { CompletionContext, CompletionResult, Completion } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";

interface SlashTemplate {
  label: string;
  detail: string;
  apply: (view: EditorView, completion: Completion, from: number, to: number) => void;
}

function insertWithCursorOffset(
  view: EditorView,
  from: number,
  to: number,
  text: string,
  cursorOffset: number
) {
  view.dispatch({
    changes: { from, to, insert: text },
    selection: { anchor: from + cursorOffset },
    scrollIntoView: true,
  });
}

function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

function getSlashTemplates(): SlashTemplate[] {
  return [
    {
      label: "/h1",
      detail: "Heading 1",
      apply: (view, _c, from, to) => insertWithCursorOffset(view, from, to, "# ", 2),
    },
    {
      label: "/h2",
      detail: "Heading 2",
      apply: (view, _c, from, to) => insertWithCursorOffset(view, from, to, "## ", 3),
    },
    {
      label: "/h3",
      detail: "Heading 3",
      apply: (view, _c, from, to) => insertWithCursorOffset(view, from, to, "### ", 4),
    },
    {
      label: "/task",
      detail: "Task checkbox item",
      apply: (view, _c, from, to) => insertWithCursorOffset(view, from, to, "- [ ] ", 6),
    },
    {
      label: "/quote",
      detail: "Blockquote",
      apply: (view, _c, from, to) => insertWithCursorOffset(view, from, to, "> ", 2),
    },
    {
      label: "/callout",
      detail: "Note callout block",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!NOTE]\n> ", 12),
    },
    {
      label: "/note",
      detail: "GitHub [!NOTE] callout",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!NOTE]\n> ", 12),
    },
    {
      label: "/tip",
      detail: "GitHub [!TIP] callout",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!TIP]\n> ", 11),
    },
    {
      label: "/important",
      detail: "GitHub [!IMPORTANT] callout",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!IMPORTANT]\n> ", 17),
    },
    {
      label: "/warning",
      detail: "GitHub [!WARNING] callout",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!WARNING]\n> ", 15),
    },
    {
      label: "/caution",
      detail: "GitHub [!CAUTION] callout",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "> [!CAUTION]\n> ", 15),
    },
    {
      label: "/table",
      detail: "Markdown table (3x2)",
      apply: (view, _c, from, to) => {
        const tpl = "| Column 1 | Column 2 | Column 3 |\n| --- | --- | --- |\n| Cell 1 | Cell 2 | Cell 3 |\n";
        view.dispatch({
          changes: { from, to, insert: tpl },
          selection: { anchor: from + 2, head: from + 10 },
          scrollIntoView: true,
        });
      },
    },
    {
      label: "/code",
      detail: "Fenced code block",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "```\n\n```", 3),
    },
    {
      label: "/mermaid",
      detail: "Mermaid flowchart diagram",
      apply: (view, _c, from, to) => {
        const tpl = "```mermaid\nflowchart TD\n  A[Start] --> B[Done]\n```\n";
        insertWithCursorOffset(view, from, to, tpl, tpl.length);
      },
    },
    {
      label: "/math",
      detail: "Display LaTeX math block",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "$$\n\n$$", 3),
    },
    {
      label: "/toc",
      detail: "Auto Table of Contents ([[TOC]])",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "[[TOC]]\n", 8),
    },
    {
      label: "/hr",
      detail: "Horizontal divider (---)",
      apply: (view, _c, from, to) =>
        insertWithCursorOffset(view, from, to, "---\n", 4),
    },
    {
      label: "/date",
      detail: "Today's date (YYYY-MM-DD)",
      apply: (view, _c, from, to) => {
        const now = new Date();
        const iso = `${now.getFullYear()}-${pad2(now.getMonth() + 1)}-${pad2(now.getDate())}`;
        insertWithCursorOffset(view, from, to, iso, iso.length);
      },
    },
    {
      label: "/time",
      detail: "Current time (HH:MM)",
      apply: (view, _c, from, to) => {
        const now = new Date();
        const t = `${pad2(now.getHours())}:${pad2(now.getMinutes())}`;
        insertWithCursorOffset(view, from, to, t, t.length);
      },
    },
  ];
}

/**
 * CodeMirror autocomplete source for Markdown slash commands (e.g. `/table`, `/callout`, `/date`).
 */
export function slashCommandSource(context: CompletionContext): CompletionResult | null {
  const line = context.state.doc.lineAt(context.pos);
  const before = line.text.slice(0, context.pos - line.from);
  const match = before.match(/(?:^|\s)(\/[a-zA-Z0-9-]*)$/);
  if (!match) return null;

  const token = match[1];
  const from = context.pos - token.length;

  return {
    from,
    options: getSlashTemplates().map((item) => ({
      label: item.label,
      detail: item.detail,
      type: "keyword",
      apply: item.apply,
    })),
    validFor: /^\/[a-zA-Z0-9-]*$/,
  };
}
