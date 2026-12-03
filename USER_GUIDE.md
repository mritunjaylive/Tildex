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
1. Open **Help → About Tildex & Updates**.
2. Click **Check for Updates**. Tildex queries official GitHub Releases (`mritunjaylive/Tildex`) and fetches `SHA256SUMS.txt`.
3. When a newer build is available, click **Download & Install Update** — Tildex verifies the SHA-256 checksum of the downloaded `.exe` or `.msi` before launching the installer.

---

## 2. Window Layout, Toolbar & Right Inspector

### Integrated Title Bar
- **Left Quick Access:** **Save** (`Ctrl+S`), **Undo** (`Ctrl+Z`), and **Redo** (`Ctrl+Y`).
- **Center:** Draggable title displaying the active filename (`•` marks unsaved edits); double-click to maximize or restore.
- **Right:** Minimize, Maximize/Restore, and Close controls.

### Focused Action Toolbar
- **Left Daily Actions:** **Explorer Sidebar** (`Ctrl+\`), **New Note** (`Ctrl+N`), **Open File** (`Ctrl+O`), **Find & Replace** (`Ctrl+F`), quick formatting (`Bold`, `Italic`, `Code`, `Link`), and **Insert ▾** (Headings `H1`–`H3`, lists, tasks, blockquote, callout, code block, KaTeX math, Mermaid diagram, Visual Table Editor, `[[TOC]]`, divider, templates).
- **Right Workspace & Menus:**
  - **View Pill (`Edit | Split | Preview`):** One-click view switching (`Ctrl+E`).
  - **Sync:** Enable or disable bidirectional editor-preview scroll sync.
  - **Inspector:** Toggle the dockable Right Inspector panel.
  - **Export ▾:** Print / Save as PDF, Standalone HTML, Copy HTML, Save As, Word (`.docx`), EPUB (`.epub`), LaTeX (`.tex`), and Static Site publisher.
  - **Tools ▾:** Presentation Slides, Search in Folder (`Ctrl+Shift+F`), Secondary Split Pane, Git Source Control, Version History & Diff, Undo Timeline, Knowledge Graph, Daily Calendar, Writing Stats, Focus/Typewriter/Zen (`F11`) modes, Encrypt/Decrypt, AI Assistant, Plugins, and Trash.
  - **Help ▾:** **Sample Showcase.md**, **Tildex User Guide**, **Welcome Doc**, and **About Tildex & Updates**.
  - **Command Palette** (`Ctrl+Shift+P`) & **Settings** (`Ctrl+Shift+,`).

### Unified Dockable Right Inspector
Click **Inspector** (or toggle Outline / Links from the Command Palette) to open a unified side panel with five tabs:
- **Outline:** Live heading tree with drag-to-reorder sections.
- **Links:** Inbound backlinks, outgoing `[[wiki-links]]`, and workspace `#tags`.
- **Git:** Quick branch status, stage/unstage, commit, and one-click **Diff View** modal.
- **History:** Local file snapshots list with one-click **Full Diff** side-by-side comparison.
- **Stats:** Live word/character/reading-time counters, word-goal progress bar, and Pomodoro focus timer.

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
- **Dual File Pane:** Compare or edit two tabs side-by-side via **Tools ▾ → Open Secondary File Pane**.
- **Outline Reordering:** Open **Inspector → Outline** and drag headings to reorder entire sections cleanly.
- **Knowledge Graph & Wiki-Links:** Link notes with `[[Note Name]]`, hover links for card previews, open **Tools ▾ → Knowledge Graph** for an interactive note network, and check **Inspector → Links** for `#tags` and inbound links.
- **Version History & Crash Recovery:** Unsaved buffers auto-save recovery copies cleanly on disk, and saving creates browseable snapshot diffs under **Inspector → History** or **Tools ▾ → Version History & Diff**.
- **Built-in Git:** Inspect modified files, view diffs, stage/unstage, commit, switch branches, pull, and push from **Inspector → Git** or **Tools ▾ → Git Source Control**.
- **Sandboxed Plugins & Security:** User plugins execute inside an isolated Web Worker sandbox (`await api.getContent()`, `await api.setContent()`, `await api.insertText()`, `await api.notify()`) with a 5-second timeout, while filesystem commands enforce active workspace & user-opened file boundaries.
- **Encryption:** Lock sensitive notes using **Tools ▾ → Encrypt / Decrypt Buffer** (AES-256-GCM encrypted `.tildex-enc` files).
- **AI Writing Assistant:** Connect Ollama or any OpenAI-compatible local/cloud endpoint in **Settings**; requests are proxied cleanly through Rust without exposing credentials in WebView fetch state.

---

## 5. Printing, Save as PDF & Presentations

### Clean PDF Export
1. Open **Export ▾ → Print / Save as PDF…**.
2. Configure **Page Size** (`A4` / `Letter`), **Margins** (`Narrow` / `Normal` / `Wide`), **Scale**, and options:
   - **Print light background on white paper** (enabled by default — ensures crisp readability for code blocks, callouts, tables, and Mermaid diagrams even when using Dark Mode).
   - **Show browser date/time & URL footer** (unchecked by default for clean distraction-free PDFs).

### Presentation Slides Mode
- Separate slides with `---` horizontal rules and click **Tools ▾ → Presentation Slides**.
- **Auto-Fit** scales long slides to fit the viewport cleanly without clipping; press **`F`** or click the **Fit / Scroll** toggle anytime, and use **`←` / `→`** or **Space** to navigate.

---

## 6. Customization & Settings

Open **Settings** (`Ctrl+Shift+,`) to configure:
- **Themes:** Light, Dark (True Black `#080808`), Sepia, High Contrast, System + custom accent colors, UI density, and UI zoom (`75%`–`200%`).
- **Editor:** Font preset, ligatures, font size, line height, tab size, word wrap, line numbers, **Default / Vim / Emacs** keymaps, Typewriter scrolling, Focus Mode, WYSIWYG-lite Live Preview, Spell Check, and Scroll Synchronization.
- **Snippets, Custom Shortcuts & Plugins:** Configure `;` text triggers, custom keybindings, custom Preview CSS, and sandboxed Web Worker JavaScript command/`onSave` hooks.

---

## Support & Feedback

Built with ❤️ by **Mritunjay Pandey**
Email: [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in)
GitHub: https://github.com/mritunjaylive/Tildex
X: https://x.com/mritunjaylive
