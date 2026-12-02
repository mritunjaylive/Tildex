# Tildex User Guide

Welcome to **Tildex**, a local-first Markdown and plain-text desktop studio for Windows built with Tauri 2 (Rust + WebView2), Svelte 5, and CodeMirror 6.

> **Creator:** Mritunjay Pandey · **Contact:** [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in)

---

## 1. Installation & Updates

### Installing on Windows
1. Download the latest installer from [**GitHub Releases**](https://github.com/mritunjaylive/Tildex/releases/latest):
   - **`Tildex_1.0.0_x64-setup.exe`** (Recommended — installs Tildex and registers **"Open with Tildex"** in the Windows Explorer right-click menu for `.md`, `.markdown`, `.mdown`, and `.txt` files).
   - **`Tildex_1.0.0_x64_en-US.msi`** (Standard enterprise MSI package).
2. You can also toggle Explorer context-menu registration anytime inside **Settings → System Integration**.

### Checking & Installing Updates
1. Click the **`i` (About)** icon on the top-right bar or go to **Help → About**.
2. Click **Check for Updates**. Tildex queries GitHub Releases directly.
3. When a newer version or updated release build is available, click **Download & Install Update** to download and launch the installer automatically.

---

## 2. Window Layout & Ribbon Menu

### Integrated Title Bar
- **Left Quick Access:** **Save** (`Ctrl+S`), **Undo** (`Ctrl+Z`), and **Redo** (`Ctrl+Y`).
- **Center:** Draggable title displaying the active filename (`•` marks unsaved edits); double-click to maximize or restore.
- **Right:** Minimize, Maximize/Restore, and Close controls.

### Tabbed Ribbon Bar
Features are organized into six clean tabs:
- **Home:** New file, New from Template, Save As, inline formatting (`Bold`, `Italic`, `Strikethrough`, `Highlight`, `Code`, `Link`), headings (`H1`–`H3`), lists (`Bullets`, `Numbered`, `Task`, `Quote`), and `Find`.
- **Insert:** Fenced Code Block, Markdown Table, Visual Table Editor, Callout (`[!NOTE]`), KaTeX Math Block (`$$`), Mermaid Diagram, `[[TOC]]`, Image, Divider (`---`), Superscript, Subscript.
- **View:** Switch `Editor` / `Split` / `Preview` (`Ctrl+E`), toggle **Scroll Sync**, **Typewriter**, **Focus Mode**, **Zen Mode** (`F11`), **Labels** (expand command names below icons), **Explorer**, **Outline**, **Backlinks**, and **Dual File Pane**.
- **Tools:** Find, Search Folder (`Ctrl+Shift+F`), Git status/commit, Version History, Visual Undo Timeline, Trash recovery, Knowledge Graph, Daily Notes Calendar, Writing Stats & Pomodoro, AI Assistant, AES-256-GCM Note Encryption, and Plugins.
- **Export:** Print / Save as PDF, Export HTML, Copy HTML, Presentation Slides, Templates.
- **Help:** About Tildex, **Sample Markdown Showcase**, **User Guide**, Welcome Tour, Command Palette (`Ctrl+Shift+P`), Settings (`Ctrl+Shift+,`).

### Top-Right Global Controls
- **View Pill (`Edit | Split | Preview`):** One-click view switching from any tab.
- **Sync (`On / Off`):** Enable or disable bidirectional editor-preview scroll sync.
- **Labels Button:** Toggle between compact icon+tooltip mode and expanded **name-below-icon** ribbon layout.
- **Collapse Chevron (`^`):** Collapse or expand the ribbon command panel.

---

## 3. Explorer Sidebar & Working with Files

### Resizing the Explorer
- Hover between the Explorer sidebar and the editor area until the cursor changes to a resize handle, then drag horizontally (`160px`–`520px`). Width persists automatically across restarts.

### File Operations
- Right-click any file or folder in the Explorer to **Open / Edit**, **New File**, **New Folder**, **Pin to Top**, assign a **Color Label**, **Rename**, or **Move to Trash** (recoverable via the Trash icon in the sidebar header).
- Drag and drop Markdown, `.txt`, or image files directly into the Tildex window:
  - Dropping `.md` / `.markdown` / `.mdown` / `.txt` opens the file in a tab.
  - Dropping or pasting images saves them into an `assets/` folder beside your document and inserts the Markdown image link automatically.

### Opening & Editing `.txt` Plain Text Files
- `.txt` files appear in the Explorer with a **`TXT`** badge and are searchable via Quick Open (`Ctrl+P`) and Search in Folder (`Ctrl+Shift+F`).
- When editing a `.txt` file:
  - CodeMirror switches to clean **Plain Text** mode (no Markdown syntax highlights or mark hiding).
  - The Preview pane shows a clean wrapped monospace view with a top banner offering **Edit File** and **Preview as Markdown / View as Plain Text**.
  - **Save As** lets you save as either **Markdown (`.md`)** or **Plain Text (`.txt`)**.

---

## 4. Writing, Productivity & AI Features

- **Slash Commands:** Type `/` at the start of a line to quickly insert headings, tables, callouts, math blocks, Mermaid diagrams, dates, or templates.
- **Interactive Checkboxes:** Click `- [ ]` / `- [x]` checkboxes directly in Preview to update the underlying Markdown file immediately.
- **Dual File Pane:** Compare or edit two tabs side-by-side via **View → Dual Pane**.
- **Outline Reordering:** Open **View → Outline** and drag headings to reorder entire sections cleanly.
- **Knowledge Graph & Wiki-Links:** Link notes with `[[Note Name]]`, hover links for card previews, open **Tools → Graph** for an interactive note network, and check **View → Backlinks** for `#tags` and inbound links.
- **Version History & Crash Recovery:** Unsaved buffers auto-save recovery copies every 2 seconds, and saving creates browseable snapshot diffs under **Tools → History**.
- **Built-in Git:** Inspect modified files, view diffs, stage/unstage, commit, switch branches, pull, and push from **Tools → Git**.
- **Encryption:** Lock sensitive notes using **Tools → Encrypt** (AES-256-GCM encrypted `.tildex-enc` files).
- **AI Writing Assistant:** Connect Ollama or any OpenAI-compatible local/cloud endpoint in **Settings** to summarize, rewrite, or brainstorm selected text.

---

## 5. Printing, Save as PDF & Presentations

### Clean PDF Export
1. Open **Export → Print / PDF**.
2. Configure **Page Size** (`A4` / `Letter`), **Margins** (`Narrow` / `Normal` / `Wide`), **Scale**, and options:
   - **Print light background on white paper** (enabled by default — ensures crisp readability for code blocks, callouts, tables, and Mermaid diagrams even when using Dark Mode).
   - **Show browser date/time & URL footer** (unchecked by default for clean distraction-free PDFs).

### Presentation Slides Mode
- Separate slides with `---` horizontal rules and click **Export → Slides**.
- **Auto-Fit** scales long slides to fit the viewport cleanly without clipping; press **`F`** or click the **Fit / Scroll** toggle anytime, and use **`←` / `→`** or **Space** to navigate.

---

## 6. Customization & Settings

Open **Settings** (`Ctrl+Shift+,`) to configure:
- **Themes:** Light, Dark (True Black `#080808`), Sepia, High Contrast, System + custom accent colors, UI density, and UI zoom (`75%`–`200%`).
- **Editor:** Font preset, ligatures, font size, line height, tab size, word wrap, line numbers, **Default / Vim / Emacs** keymaps, Typewriter scrolling, Focus Mode, WYSIWYG-lite Live Preview, Spell Check, and Scroll Synchronization.
- **Snippets, Custom Shortcuts & Plugins:** Configure `;` text triggers, custom keybindings, custom Preview CSS, and JavaScript command/`onSave` hooks.

---

## Support & Feedback

Built with ❤️ by **Mritunjay Pandey**
Email: [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in)
GitHub: https://github.com/mritunjaylive/Tildex
