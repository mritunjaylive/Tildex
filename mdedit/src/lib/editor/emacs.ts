import type { Extension } from "@codemirror/state";
import { keymap } from "@codemirror/view";
import {
  cursorCharLeft,
  cursorCharRight,
  cursorLineUp,
  cursorLineDown,
  cursorLineStart,
  cursorLineEnd,
  cursorGroupForward,
  cursorGroupBackward,
  cursorPageDown,
  cursorPageUp,
  deleteCharForward,
  deleteToLineEnd,
} from "@codemirror/commands";

/**
 * Core Emacs keybinding extension for CodeMirror.
 */
export function emacsExtension(): Extension {
  return keymap.of([
    { key: "Ctrl-f", run: cursorCharRight },
    { key: "Ctrl-b", run: cursorCharLeft },
    { key: "Ctrl-n", run: cursorLineDown },
    { key: "Ctrl-p", run: cursorLineUp },
    { key: "Ctrl-a", run: cursorLineStart },
    { key: "Ctrl-e", run: cursorLineEnd },
    { key: "Ctrl-d", run: deleteCharForward },
    { key: "Ctrl-k", run: deleteToLineEnd },
    { key: "Alt-f", run: cursorGroupForward },
    { key: "Alt-b", run: cursorGroupBackward },
    { key: "Ctrl-v", run: cursorPageDown },
    { key: "Alt-v", run: cursorPageUp },
  ]);
}
