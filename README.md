# Tildex

A fast, distraction-free, **fully offline** Markdown & plain-text studio for Windows.

Built with **Tauri 2** (Rust + WebView2) · **Svelte 5** · **TypeScript** · **CodeMirror 6**.

> **Made with ❤️ by Mritunjay Pandey** · Contact: [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in)
>
> 📖 **[User Guide](USER_GUIDE.md)** · ✨ **[Sample Markdown & Embed Showcase](SAMPLE_MARKDOWN_SHOWCASE.md)**

---

## Download & Install

Pre-built Windows installers (`.exe` NSIS setup & `.msi`) are automatically published to [**GitHub Releases**](https://github.com/mritunjaylive/Tildex/releases/latest) on every push to `main`:

- **Windows NSIS Installer:** `Tildex_*_x64-setup.exe` (includes `"Open with Tildex"` Explorer context menu for `.md`, `.markdown`, `.mdown`, and `.txt`)
- **Windows MSI Installer:** `Tildex_*_x64_en-US.msi`
- **In-App Updater:** Open **Help → About Tildex** (or the `i` icon) and click **Check for Updates** to check GitHub Releases and download/launch the latest installer directly.

---

## Features

### Interface & Navigation
- **Integrated Title Bar** with Quick Access buttons (**Save**, **Undo**, **Redo**), draggable document title, and custom window controls
- **MS Word / VS Code Tabbed Ribbon Menu** grouped into **Home**, **Insert**, **View**, **Tools**, **Export**, and **Help** — icon-first with hover tooltips and a 1-click toggle to expand command names **below icons**
- **Resizable Explorer Sidebar** (`160px`–`520px`, persisted across sessions), file color labels, pinned files, drag-and-drop move, rename, and Trash recovery
- **Dual File Pane** for side-by-side editing/viewing, draggable/reorderable tabs, and session restore
- **6 UI Themes** (Light, True-Black Dark `#080808`, Sepia, High Contrast, System) + custom accent colors and zoom

### Editor & Plain Text (`.txt`)
- **Markdown & `.txt` detection**: Plain-text (`.txt`) files open with dedicated plain-text editing, `TXT` explorer badges, a status bar indicator, and optional Markdown preview toggle
- **JetBrains Mono** bundled offline (`@fontsource-variable/jetbrains-mono`) with ligatures, Cascadia Code / Fira Code / Consolas / Inter presets
- **Syntax Schemes**: Vivid High-Contrast, Monokai Pro, Solar Amber
- **Keymaps**: Default, **Vim**, and **Emacs** modes
- Typewriter scrolling, Focus Mode (paragraph/sentence dimming), WYSIWYG-lite Live Preview, Spell Check, Slash Commands (`/`), Snippets, and Find/Replace (`Ctrl+F`)

### Preview, Math, Diagrams & Print/PDF
- CommonMark + GFM: tables, interactive task checkboxes (`- [ ]` / `- [x]`), strikethrough, highlight (`==text==`), superscript/subscript, footnotes, definitions, collapsibles (`::: details`), and `[[TOC]]`
- **GitHub Callouts** (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`)
- **Syntax-highlighted code blocks** rendered in Rust via **syntect** with language header & Copy button
- **KaTeX math** (`$...$` inline and `$$...$$` block) + **Mermaid diagrams** (auto-switches to light theme on white-paper PDF export)
- **Bidirectional Scroll Sync** between Editor and Preview with an instant **Sync: On/Off** toggle in the Ribbon, Settings, and Command Palette
- **Multi-page Print & Save as PDF** with clean top/bottom margins, optional browser URL/date footer suppression, and light-paper mode
- **Presentation Mode** (`---` slide decks) with Auto-Fit scaling and Scroll toggle

### Productivity, Knowledge Graph & Security
- **Knowledge Graph**, Backlinks, `#tag` discovery, and `[[wiki-link]]` hover previews
- **Daily Notes Calendar**, **Writing Goals**, Readability metrics, and **Pomodoro Timer**
- **Version Snapshots & Visual Undo Timeline**, plus built-in **Git** panel (status, diff, stage, commit, branch, push/pull)
- **AES-256-GCM Note Encryption** (`.tildex-enc`) and local/OpenAI-compatible **AI Writing Assistant**
- **Export & Import**: HTML, PDF, DOCX, EPUB, LaTeX (`.tex`), Static Site publisher, and DOCX/HTML/ENEX/TXT import

---

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Bold | `Ctrl+B` |
| Italic | `Ctrl+I` |
| Link | `Ctrl+K` |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` |
| Open file / Quick open | `Ctrl+O` / `Ctrl+P` |
| Save / Save as | `Ctrl+S` / `Ctrl+Shift+S` |
| New / Close tab | `Ctrl+T` / `Ctrl+W` |
| Find / Find in folder | `Ctrl+F` / `Ctrl+Shift+F` |
| Command palette | `Ctrl+Shift+P` |
| Cycle View Mode (Edit / Split / Preview) | `Ctrl+E` |
| Toggle Sidebar | `Ctrl+\` |
| Zen Mode | `F11` |
| Settings | `Ctrl+Shift+,` |

---

## Prerequisites & Local Development

| Tool | Version | Install |
|---|---|---|
| **Rust + Cargo** | stable (≥ 1.77) | https://rustup.rs |
| **Node.js** | LTS (≥ 20) | https://nodejs.org |
| **WebView2 Runtime** | any | Pre-installed on Windows 11 ([download](https://developer.microsoft.com/en-us/microsoft-edge/webview2/)) |

```powershell
# 1. Install dependencies
cd mdedit
npm install

# 2. Run in dev mode
npm run tauri dev

# 3. Build Windows installers (.exe & .msi)
npx tauri build --bundles nsis,msi
```

Release artifacts are written to:
- `mdedit/src-tauri/target/release/bundle/nsis/Tildex_1.0.0_x64-setup.exe`
- `mdedit/src-tauri/target/release/bundle/msi/Tildex_1.0.0_x64_en-US.msi`
- `mdedit/src-tauri/target/release/Tildex.exe`

---

## Running Tests

```powershell
cd mdedit
npx svelte-check --tsconfig ./tsconfig.json --threshold error
npm test
cd src-tauri
cargo test --lib
```

---

## Author & License

- **Creator:** Mritunjay Pandey ([mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in))
- **License:** MIT
