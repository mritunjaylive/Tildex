import sampleShowcaseMd from "../../../SAMPLE_MARKDOWN_SHOWCASE.md?raw";
import userGuideMd from "../../../USER_GUIDE.md?raw";

export interface DocTemplate {
  id: string;
  title: string;
  description: string;
  badge: string;
  suggestedName: string;
  build: () => string;
}

function todayIso(): string {
  const d = new Date();
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

export const DOCUMENT_TEMPLATES: DocTemplate[] = [
  {
    id: "welcome",
    title: "Welcome & Feature Tour",
    description: "Interactive tour of Tildex syntax, callouts, math, Mermaid, TOC, and shortcuts.",
    badge: "Guide",
    suggestedName: "Welcome to Tildex.md",
    build: () => `---
title: Welcome to Tildex
mode: Local-First Markdown Studio
---

# Welcome to Tildex

[[TOC]]

> [!NOTE]
> Tildex renders Markdown in **Rust** with instant block-level updates, true-black dark mode, and full offline privacy.

## Essential Shortcuts

| Shortcut | Action |
| --- | --- |
| \`Ctrl+N\` / \`Ctrl+T\` | New tab |
| \`Ctrl+O\` | Open file |
| \`Ctrl+P\` | Quick Open workspace files (fuzzy search) |
| \`Ctrl+Shift+P\` | Command Palette (all actions & templates) |
| \`Ctrl+E\` | Cycle Editor / Split / Preview view |
| \`F11\` | Zen mode |
| \`/\` | Open Slash Commands (\`/table\`, \`/callout\`, \`/date\`, \`/mermaid\`) |

## Interactive Task Lists

Try clicking the checkboxes directly in the Preview pane — changes sync right back to the editor:

- [x] True-black dark mode & syntax color schemes
- [x] Recursive fuzzy Quick Open (\`Ctrl+P\`)
- [x] Image paste from clipboard & drag-and-drop
- [ ] Type \`/\` on a new line to try slash commands
- [ ] Open a workspace folder from the sidebar

## GitHub Callouts

> [!TIP]
> Paste a URL while text is selected in the editor to turn it into a Markdown link automatically.

> [!WARNING]
> External file changes appear as a non-blocking toast with a **Reload** button so you never lose unsaved work.

## Code, Math & Diagrams

\`\`\`rust
fn greet(name: &str) -> String {
    format!("Hello from {}, powered by Rust + Tauri!", name)
}
\`\`\`

Inline math like $E = mc^2$ and block equations render with KaTeX:

$$
\\int_0^\\infty e^{-x^2}\\,dx = \\frac{\\sqrt{\\pi}}{2}
$$

\`\`\`mermaid
flowchart LR
  Write[Write Markdown] --> Parse[Rust Renderer]
  Parse --> Preview[Live Split Preview]
  Preview --> Export[HTML / Print PDF]
\`\`\`
`,
  },
  {
    id: "meeting",
    title: "Meeting Notes",
    description: "Structured agenda, discussion notes, decisions, and action checkboxes.",
    badge: "Work",
    suggestedName: `Meeting-${todayIso()}.md`,
    build: () => `# Meeting Notes — ${todayIso()}

**Attendees:** 
**Facilitator:** 

## Agenda

1. Status updates
2. Key blockers
3. Next sprint priorities

## Discussion Notes

- 

## Decisions Made

> [!IMPORTANT]
> Record key decisions and owners clearly here.

## Action Items

- [ ] Follow up on deliverables (@owner — due ${todayIso()})
- [ ] Share summary notes with team
`,
  },
  {
    id: "readme",
    title: "Project README",
    description: "Clean open-source project README with TOC, setup steps, and usage guide.",
    badge: "Docs",
    suggestedName: "README.md",
    build: () => `# Project Name

Short one-line description of what this project does and why it exists.

[[TOC]]

## Features

- Fast and lightweight
- Simple configuration
- Cross-platform support

## Installation

\`\`\`bash
git clone https://github.com/username/project.git
cd project
\`\`\`

## Usage

\`\`\`bash
# Run the application
npm start
\`\`\`

> [!TIP]
> Add screenshots or architecture diagrams using \`/mermaid\` or drag-and-drop images directly into Tildex.

## License

MIT
`,
  },
  {
    id: "blog",
    title: "Blog Post / Article",
    description: "Long-form article starter with YAML front-matter, outline sections, and summary.",
    badge: "Writing",
    suggestedName: `Article-${todayIso()}.md`,
    build: () => `---
title: Untitled Article
author: Author Name
date: ${todayIso()}
tags: writing, draft
---

# Article Title

Start with a compelling opening paragraph that frames the core problem or insight.

## Context & Background

Explain why this matters now and what readers should keep in mind.

## Main Takeaways

1. **First key point** — supporting details or example.
2. **Second key point** — supporting details or code snippet.
3. **Third key point** — supporting details.

> [!NOTE]
> Summarize the core takeaway in a single memorable sentence.

## Conclusion

Wrap up with next steps or a question for the reader.
`,
  },
  {
    id: "journal",
    title: "Daily Journal",
    description: "Focused daily log for top 3 priorities, scratchpad notes, and reflection.",
    badge: "Personal",
    suggestedName: `Journal-${todayIso()}.md`,
    build: () => `# Daily Log — ${todayIso()}

## Top 3 Priorities

- [ ] Priority 1
- [ ] Priority 2
- [ ] Priority 3

## Notes & Scratchpad

- 

## End-of-Day Reflection

- **What went well:** 
- **What I learned:** 
- **Tomorrow's focus:** 
`,
  },
];

export function getWelcomeMarkdown(): string {
  return DOCUMENT_TEMPLATES[0].build();
}

export function getSampleShowcaseMarkdown(): string {
  return sampleShowcaseMd;
}

export function getUserGuideMarkdown(): string {
  return userGuideMd;
}
