import type { CompletionContext, CompletionResult } from "@codemirror/autocomplete";
import { get } from "svelte/store";
import { workspaceIndex } from "../stores/workspaceIndex";
import { settings } from "../stores/settings";

const EMOJI_LIST: [string, string][] = [
  ["smile", "😊"], ["grin", "😀"], ["joy", "😂"], ["wink", "😉"], ["thinking", "🤔"],
  ["sunglasses", "😎"], ["rocket", "🚀"], ["sparkles", "✨"], ["fire", "🔥"], ["star", "⭐"],
  ["heart", "❤️"], ["thumbsup", "👍"], ["thumbsdown", "👎"], ["clap", "👏"], ["wave", "👋"],
  ["eyes", "👀"], ["tada", "🎉"], ["check", "✅"], ["x", "❌"], ["warning", "⚠️"],
  ["info", "ℹ️"], ["bulb", "💡"], ["memo", "📝"], ["book", "📖"], ["bookmark", "🔖"],
  ["bug", "🐛"], ["wrench", "🔧"], ["hammer", "🔨"], ["gear", "⚙️"], ["lock", "🔒"],
  ["key", "🔑"], ["pin", "📌"], ["link", "🔗"], ["calendar", "📅"], ["clock", "🕒"],
  ["bell", "🔔"], ["zap", "⚡"], ["coffee", "☕"], ["trophy", "🏆"], ["target", "🎯"],
  ["folder", "📁"], ["file", "📄"], ["search", "🔍"], ["100", "💯"],
];

/**
 * Autocomplete for `:emoji:` shortcodes, `[text](file-path)` links, and custom user snippets.
 */
export function extraMarkdownCompletionSource(context: CompletionContext): CompletionResult | null {
  const line = context.state.doc.lineAt(context.pos);
  const before = line.text.slice(0, context.pos - line.from);

  // 1. :emoji:
  const emojiMatch = before.match(/(?:^|\s)(:[a-zA-Z0-9_+-]*)$/);
  if (emojiMatch) {
    const token = emojiMatch[1];
    const from = context.pos - token.length;
    return {
      from,
      options: EMOJI_LIST.map(([name, char]) => ({
        label: `:${name}:`,
        detail: char,
        type: "keyword",
        apply: char,
      })),
      validFor: /^:[a-zA-Z0-9_+-]*$/,
    };
  }

  // 2. [label](path completion
  const pathMatch = before.match(/\]\(([^()\n]*)$/);
  if (pathMatch) {
    const typed = pathMatch[1];
    const from = context.pos - typed.length;
    const { notes } = get(workspaceIndex);
    if (notes.length > 0) {
      return {
        from,
        options: notes.map((n) => ({
          label: n.relative_path.replace(/\\/g, "/"),
          detail: n.name,
          type: "text",
          apply: `${n.relative_path.replace(/\\/g, "/")})`,
        })),
        validFor: /^[^()\n]*$/,
      };
    }
  }

  // 3. Custom Snippets (trigger word like `;sig`, `;todo`)
  const snippetMatch = before.match(/(?:^|\s)([;a-zA-Z0-9_-]{2,})$/);
  if (snippetMatch) {
    const token = snippetMatch[1];
    const { snippets } = get(settings);
    const matching = snippets.filter((s) => s.trigger.startsWith(token));
    if (matching.length > 0 && token.startsWith(";")) {
      const from = context.pos - token.length;
      return {
        from,
        options: matching.map((s) => ({
          label: s.trigger,
          detail: s.description || s.expansion.slice(0, 32),
          type: "snippet",
          apply: s.expansion,
        })),
        validFor: /^[;a-zA-Z0-9_-]*$/,
      };
    }
  }

  return null;
}
