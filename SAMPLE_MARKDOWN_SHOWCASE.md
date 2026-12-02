---
title: Tildex Markdown & Embed Showcase
author: Tildex Learning Lab
category: Reference & Formatting Examples
---

# Tildex Complete Formatting & Embed Showcase

Use this document in **Split** or **Preview** mode (`Ctrl+E`) to learn and test every formatting syntax, math formula, diagram, callout, and embedded media block supported by Tildex.

[[TOC]]

---

## 1. Headings & Custom Anchors {#custom-headings}

Standard ATX headings (`#` through `######`) generate automatic navigation slugs and Table of Contents entries:

### Level 3 Subheading
#### Level 4 Subheading
##### Level 5 Note Heading
###### Level 6 Micro Heading

You can also link directly to any section like [Jump to Custom Heading](#custom-headings) or [Jump to Math](#katex-math).

---

## 2. Inline Text Formatting & Abbreviations

*[HTML]: HyperText Markup Language
*[GFM]: GitHub Flavored Markdown

- **Bold text** using `**bold**`
- *Italic text* using `_italic_` or `*italic*`
- ***Bold and Italic*** using `***both***`
- ~~Strikethrough~~ using `~~strikethrough~~`
- ==Highlighted text== using `==highlight==`
- Chemical & math scripts: Water is H~2~O (`H~2~O`) and Einstein wrote x^2^ (`x^2^`)
- Inline code: `` `cargo test --lib` ``
- Keyboard shortcuts: Press <kbd>Ctrl</kbd> + <kbd>S</kbd> to save, <kbd>Ctrl</kbd> + <kbd>E</kbd> to switch views
- Emoji shortcodes: :rocket: :sparkles: :fire: :star: :heart:
- Abbreviations (hover over GFM or HTML): GFM extends Markdown with tables and tasks, rendering safe HTML.

---

## 3. Links, Footnotes & Wiki-Links

- Standard hyperlink: [Tildex on GitHub](https://github.com/mritunjaylive/Tildex)
- Autolink: https://katex.org
- Wiki-links (workspace notes): [[README]] and with custom label [[USER_GUIDE|Read the User Guide]]
- Inline footnote reference: Markdown stays clean while keeping citations readable.[^1]

[^1]: Footnotes automatically collect at the bottom of the rendered document.

---

## 4. Lists, Nested Lists & Interactive Task Lists

Try clicking the checkboxes in the **Preview** pane — changes sync directly back to the Markdown source:

- [x] Integrated Title Bar with Save, Undo & Redo
- [x] Tabbed Ribbon Menu (Home, Insert, View, Tools, Export, Help)
- [ ] Click this checkbox in Preview to mark it complete
- [ ] Experiment with `/table` or `/callout` slash commands in the editor

1. First ordered step
   - Nested bullet item A
   - Nested bullet item B
2. Second ordered step
   1. Sub-step 2.1
   2. Sub-step 2.2

---

## 5. Tables (Aligned Columns)

| Feature | Alignment | Shortcut / Syntax | Status |
| :--- | :---: | :--- | ---: |
| Left aligned | Center | `Ctrl+B` Bold | Ready |
| Math engine | KaTeX | `$E = mc^2$` | Active |
| Diagrams | Mermaid | ```` ```mermaid ```` | Active |
| Plain Text | `.txt` | Explorer / Open Dialog | Active |

---

## 6. Definition Lists & Collapsibles

Markdown
: A lightweight plain-text formatting syntax designed for readability.

Tildex
: Local-first desktop studio powered by Rust (`pulldown-cmark`, `syntect`, `ammonia`) and Svelte 5.

::: details Click to expand hidden code & notes
Inside a `::: details` collapsible block you can include **formatted text**, lists, or inline math like $a^2 + b^2 = c^2$.
:::

---

## 7. GitHub Callouts (Admonitions)

> [!NOTE]
> Use `[!NOTE]` for helpful background information and context.

> [!TIP]
> Paste a URL over selected text in the editor to turn it into `[selected](url)` automatically!

> [!IMPORTANT]
> Scroll synchronization works in both directions and can be toggled from the top Ribbon bar (`Sync: On/Off`).

> [!WARNING]
> External edits to an open file trigger a non-blocking **Reload** banner so unsaved changes are never overwritten.

> [!CAUTION]
> Always store encrypted `.tildex-enc` passphrases safely — AES-256-GCM encryption cannot be recovered without the key.

---

## 8. Syntax-Highlighted Code Blocks

```rust
fn main() {
    let engine = "pulldown-cmark + syntect";
    println!("Tildex rendering via {}", engine);
}
```

```typescript
interface NoteStats {
  words: number;
  readingMinutes: number;
}

export const estimateReadTime = (words: number): NoteStats => ({
  words,
  readingMinutes: Math.max(1, Math.round(words / 200)),
});
```

```json
{
  "app": "Tildex",
  "supports": ["md", "markdown", "mdown", "txt"],
  "math": "KaTeX",
  "diagrams": "Mermaid"
}
```

---

## 9. LaTeX Math Expressions {#katex-math}

Inline math keeps variables, subscripts, and Greek letters intact:
Euler's identity $e^{i\pi} + 1 = 0$, indexed sums $\sum_{k=1}^n a_k$, and quadratic roots $x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}$.

Display block math centers cleanly:

$$
\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}
$$

$$
\mathbf{A} = \begin{bmatrix} \cos\theta & -\sin\theta \\ \sin\theta & \cos\theta \end{bmatrix}
$$

---

## 10. Mermaid Diagrams

```mermaid
flowchart LR
  Edit[Write .md or .txt] --> Rust[Rust Block Parser]
  Rust --> Sanitize[Ammonia + Syntect]
  Sanitize --> Preview[KaTeX & Mermaid Preview]
  Preview --> Export[PDF / HTML / DOCX / Slides]
```

```mermaid
sequenceDiagram
  participant User
  participant Editor as CodeMirror 6
  participant Core as Rust Backend
  User->>Editor: Type Markdown
  Editor->>Core: Incremental block diff (30ms)
  Core-->>Editor: Sanitized HTML blocks
```

---

## 11. Embedded Images, Audio, Video & PDFs

### Offline Embedded Image (Inline SVG Data URI)

![Tildex Sample Badge](data:image/svg+xml;utf8,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%22340%22%20height%3D%2272%22%20viewBox%3D%220%200%20340%2072%22%3E%3Crect%20width%3D%22340%22%20height%3D%2272%22%20rx%3D%2212%22%20fill%3D%22%230F172A%22%2F%3E%3Cpath%20d%3D%22M28%2038%20C36%2026%2C%2044%2026%2C%2050%2036%20C56%2046%2C%2064%2046%2C%2072%2034%22%20fill%3D%22none%22%20stroke%3D%22%2334D399%22%20stroke-width%3D%226%22%20stroke-linecap%3D%22round%22%2F%3E%3Ctext%20x%3D%2292%22%20y%3D%2233%22%20fill%3D%22%23F8FAFC%22%20font-family%3D%22Segoe%20UI%2Csans-serif%22%20font-size%3D%2216%22%20font-weight%3D%22700%22%3ETildex%20Offline%20Preview%3C%2Ftext%3E%3Ctext%20x%3D%2292%22%20y%3D%2252%22%20fill%3D%22%2394A3B8%22%20font-family%3D%22Segoe%20UI%2Csans-serif%22%20font-size%3D%2212%22%3EClick%20any%20image%20in%20Preview%20for%20Lightbox%20zoom%3C%2Ftext%3E%3C%2Fsvg%3E)

### Syntax for Local Images, Video, Audio & PDFs

Tildex resolves local relative paths against the active document's folder automatically (plus supports clipboard image paste & drag-and-drop into `assets/`):

```markdown
<!-- Standard Image (click in Preview to open Zoom Lightbox) -->
![Architecture Diagram](./assets/diagram.png)

<!-- Video Embed (.mp4, .webm, .mov) -->
![Demo Recording](./media/demo.mp4)

<!-- Audio Embed (.mp3, .wav, .ogg, .m4a) -->
![Voice Note](./audio/notes.mp3)

<!-- Embedded PDF Viewer (.pdf) -->
![Reference Sheet](./docs/manual.pdf)
```

---

## 12. Presentation Slides Tip

Use horizontal dividers (`---` on their own blank-separated line) and click **Export → Slides** to launch Presentation Mode with Auto-Fit scaling and keyboard navigation (`←` / `→`, `F` for Fit/Scroll, `Esc` to exit).
