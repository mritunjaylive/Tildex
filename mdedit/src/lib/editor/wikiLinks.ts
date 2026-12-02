import type { CompletionContext, CompletionResult } from "@codemirror/autocomplete";
import { get } from "svelte/store";
import { workspaceIndex, collectTagGroups } from "../stores/workspaceIndex";

/**
 * Autocomplete `[[wiki-links]]` from indexed workspace notes and `#tags` from indexed tags.
 */
export function wikiAndTagCompletionSource(context: CompletionContext): CompletionResult | null {
  const line = context.state.doc.lineAt(context.pos);
  const before = line.text.slice(0, context.pos - line.from);

  // 1. [[wiki-link completion
  const wikiMatch = before.match(/\[\[([^\[\]\n]*)$/);
  if (wikiMatch) {
    const query = wikiMatch[1];
    const from = context.pos - query.length;
    const { notes } = get(workspaceIndex);
    const seen = new Set<string>();
    const options = notes
      .filter((n) => {
        if (seen.has(n.name.toLowerCase())) return false;
        seen.add(n.name.toLowerCase());
        return true;
      })
      .map((n) => ({
        label: n.name,
        detail: n.relative_path,
        type: "text",
        apply: `${n.name}]]`,
      }));

    if (options.length === 0) return null;
    return {
      from,
      options,
      validFor: /^[^\[\]\n]*$/,
    };
  }

  // 2. #tag completion
  const tagMatch = before.match(/(?:^|\s)#([a-zA-Z0-9_/-]*)$/);
  if (tagMatch) {
    const partial = tagMatch[1];
    const from = context.pos - partial.length;
    const { notes } = get(workspaceIndex);
    const tags = collectTagGroups(notes);
    if (tags.length === 0) return null;

    return {
      from,
      options: tags.map((g) => ({
        label: g.tag,
        detail: `${g.notes.length} note${g.notes.length === 1 ? "" : "s"}`,
        type: "keyword",
        apply: g.tag,
      })),
      validFor: /^[a-zA-Z0-9_/-]*$/,
    };
  }

  return null;
}
