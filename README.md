# Tildex

A fast, distraction-free, **fully offline** Markdown editor and viewer for Windows.

Built with **Tauri 2** (Rust + WebView2) · **Svelte 5** · **TypeScript** · **CodeMirror 6**.

---

## Features

### Editor
- **JetBrains Mono** bundled offline (`@fontsource-variable/jetbrains-mono`) with optional font ligatures, or choose Cascadia Code / Fira Code / Consolas / custom font
- High-contrast syntax highlighting schemes (**Vivid High-Contrast**, **Monokai Pro**, **Solar Amber**) with live light & true-black dark themes
- Line numbers, word wrap, 2/4-space tabs, active-line highlight, bracket matching
- Auto-continue lists (unordered, ordered, task lists)
- Table helper: `Tab` moves between cells and appends new rows
- Formatting shortcuts: bold, italic, strikethrough, link, code, headings, lists, task lists
- Find / Replace with regex and case-sensitive options
- Multi-cursor editing & per-tab undo/redo history

### Preview
- CommonMark + GFM: tables, task lists, strikethrough, autolinks, footnotes
- Syntax-highlighted code blocks (Rust-side via **syntect**)
- **KaTeX** math: `$...$` inline and `$$...$$` block (lazy-loaded)
- **Mermaid** diagrams (lazy-loaded, theme-aware SVG cache)
- YAML front matter rendered as a metadata table
- `requestAnimationFrame`-throttled scroll sync + click-to-jump to source line

### View modes & UI
- **Inter** UI font bundled offline (`@fontsource-variable/inter`)
- True-black dark mode (`#080808`), clean light mode, or follow OS theme
- Customizable UI accent color (presets + custom color picker), UI density (`comfortable` / `compact`), UI font size, preview style (`github` / `serif`), and preview reading width
- Editor only · Split (side-by-side) · Preview only — cycle with **Ctrl+E**
- Resizable split divider (drag or arrow keys)
- Zen mode (**F11**)

### Files & Windows Integration
- Native open / save / save-as dialogs + drag-and-drop file opening
- **"Open with Tildex" Windows Explorer context menu** for `.md`, `.markdown`, and `.mdown` files (registered automatically by the NSIS installer and toggleable live in Settings or Command Palette)
- Nested directory explorer sidebar with active-file highlight
- Draggable/reorderable tabs with dirty indicators and unsaved-changes confirmation on close
- Atomic file writes & 2-second crash recovery files (`.tildex_recovery_*.md`)
- Multi-file external change watcher
- Session restore & Recent Files list (Command Palette + Sidebar empty state)
- Command-line open: `Tildex.exe file.md`

### Export & Search
- **HTML export**: standalone offline HTML with embedded CSS
- **PDF export**: native print-to-PDF (`Ctrl+P` print flow / toolbar print button)
- **Find in folder**: fast workspace search across `.md`, `.markdown`, and `.mdown` files via ripgrep internals (`ignore` + `grep-searcher`)

---

## Keyboard shortcuts

| Action | Shortcut |
|--------|----------|
| Bold | `Ctrl+B` |
| Italic | `Ctrl+I` |
| Link | `Ctrl+K` |
| Open file | `Ctrl+O` |
| Save | `Ctrl+S` |
| Save as | `Ctrl+Shift+S` |
| New tab | `Ctrl+T` |
| Close tab | `Ctrl+W` |
| Quick open file | `Ctrl+P` |
| Command palette | `Ctrl+Shift+P` |
| Find / Replace | `Ctrl+F` |
| Find in folder | `Ctrl+Shift+F` |
| Cycle view mode | `Ctrl+E` |
| Toggle sidebar | `Ctrl+\` |
| Zen mode | `F11` |
| Settings | `Ctrl+Shift+,` |

---

## Prerequisites

| Tool | Version | Install |
|------|---------|---------|
| **Rust + Cargo** | stable (≥ 1.77) | https://rustup.rs |
| **Node.js** | LTS (≥ 20) | https://nodejs.org |
| **WebView2 runtime** | any | Pre-installed on Windows 11; [download](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) for Windows 10 |

---

## Getting started

```powershell
# 1. Enter the app directory and install JS dependencies
cd mdedit
npm install

# 2. Run in dev mode (opens window with hot reload)
npm run tauri dev

# 3. Build release installer & portable executable
npm run tauri build
```

The release build produces:
- `mdedit/src-tauri/target/release/bundle/nsis/Tildex_1.0.0_x64-setup.exe` — NSIS installer (adds `"Open with Tildex"` context menu)
- `mdedit/src-tauri/target/release/bundle/msi/Tildex_1.0.0_x64_en-US.msi` — MSI installer
- `mdedit/src-tauri/target/release/Tildex.exe` — portable executable

---

## Project structure

```
├── README.md
└── mdedit/
    ├── public/                       # Web favicon (favicon.svg)
    ├── src/                          # Svelte 5 frontend
    │   ├── lib/
    │   │   ├── editor/               # CodeMirror 6 setup, syntax schemes, keymaps, lists
    │   │   ├── preview/              # Block renderer, DOM patcher, math, mermaid, scroll sync
    │   │   ├── stores/               # Tabs, settings, workspace, session
    │   │   └── components/           # Toolbar, TabBar, Sidebar, EditorPane, PreviewPane, Modals
    │   ├── styles/                   # Design tokens, global CSS, print stylesheet
    │   ├── App.svelte                # Root component
    │   └── main.ts
    ├── src-tauri/                    # Rust backend (Tauri 2)
    │   ├── icons/                    # Generated app icons (ICO, ICNS, PNG, Store logos)
    │   ├── nsis/hooks.nsh            # NSIS install/uninstall context menu hooks
    │   └── src/
    │       ├── render/               # pulldown-cmark parser, block cache, ammonia, syntect
    │       ├── fs/                   # Atomic I/O, recovery, recent files, multi-file watcher
    │       ├── search/               # Find-in-folder (ripgrep internals)
    │       ├── export/               # Standalone HTML export, embedded CSS
    │       ├── os.rs                 # Windows Explorer "Open with Tildex" context menu
    │       ├── lib.rs                # Tauri setup, startup CLI/context-menu file handling
    │       └── main.rs
    └── tests/
        ├── fixtures/basic.md
        └── patcher.test.ts           # Vitest DOM patcher unit tests
```

---

## Running tests

```powershell
# Type & Svelte check
npm run check

# Frontend unit tests
npm test

# Rust unit tests
cd src-tauri
cargo test --lib
```

---

## Architecture

```
┌────────── WebView (Svelte 5 UI) ────────────────────┐
│  CodeMirror 6  ──text diff──►  IPC (Tauri commands) │
│  Preview DOM   ◄──HTML blocks──  IPC                │
│  KaTeX / Mermaid (lazy, frontend)                   │
└──────────────────────┬──────────────────────────────┘
                       │
┌──────────────────────▼──────────────────────────────┐
│ Rust core (src-tauri)                               │
│  • pulldown-cmark + async spawn_blocking renderer   │
│  • Block cache: direct block diffing                │
│  • ammonia: XSS-safe HTML sanitization              │
│  • syntect: syntax highlighting                     │
│  • fs: atomic writes, 2s recovery, multi-watcher    │
│  • os: Windows Explorer context menu registration   │
│  • ignore + grep-searcher: find-in-folder           │
└─────────────────────────────────────────────────────┘
```

**Render flow:**
keystroke → CodeMirror → debounce 30ms → async Rust (`spawn_blocking`) parses changed blocks only → ammonia sanitize → HTML patch → preview DOM → KaTeX/Mermaid post-process

---

## License

MIT
