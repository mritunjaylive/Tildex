import type { KeyBinding } from "@codemirror/view";
import { dispatchMarkdownFormat } from "./format";

export const markdownKeymapExtension: KeyBinding[] = [
  { key: "Ctrl-b", run: (view) => dispatchMarkdownFormat(view, "bold") },
  { key: "Ctrl-i", run: (view) => dispatchMarkdownFormat(view, "italic") },
  { key: "Ctrl-`", run: (view) => dispatchMarkdownFormat(view, "code") },
  { key: "Ctrl-k", run: (view) => dispatchMarkdownFormat(view, "link") },
];
