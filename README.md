# Tildex

A fast, distraction-free, **local-first** Markdown & plain-text studio for Windows — with native desktop polish, real-time preview, knowledge graph, Git workflow, and a built-in **MCP Server** for AI coding assistants.

Built with **Tauri 2** (Rust + WebView2) · **Svelte 5** · **TypeScript** · **CodeMirror 6**.

> **Made with ❤️ by Mritunjay Pandey** · [GitHub](https://github.com/mritunjaylive) · [X (@mritunjaylive)](https://x.com/mritunjaylive) · [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in)
>
> 📖 **[User Guide](USER_GUIDE.md)** · ✨ **[Sample Markdown & Embed Showcase](SAMPLE_MARKDOWN_SHOWCASE.md)**

---

## Download & Install

Pre-built Windows installers (`.exe` NSIS setup, `.msi`, portable binary) plus `SHA256SUMS.txt` are automatically built and published to [**GitHub Releases**](https://github.com/mritunjaylive/Tildex/releases/latest) on every push to `main`, release tag (`v*`), or manual `workflow_dispatch` release bump:

- **Windows NSIS Installer:** `Tildex_*_x64-setup.exe` (includes `"Open with Tildex"` Explorer context menu for `.md`, `.markdown`, `.mdown`, and `.txt`)
- **Windows MSI Installer:** `Tildex_*_x64_en-US.msi`
- **Portable Mode:** Pass `--portable` or place an empty `portable.txt` file alongside `Tildex.exe` to store all app data, recent files, history snapshots, and trash inside `<exe_dir>/data/`.
- **SHA-256 Checksums:** `SHA256SUMS.txt` (verified automatically by the in-app updater before launching any downloaded installer)
- **In-App Updater:** Open **Help → About Tildex & Updates** and click **Check for Updates** to verify the release checksum and install updates directly from GitHub Releases.
- **Package Manifests:** Scoop ([packaging/scoop/tildex.json](packaging/scoop/tildex.json)) and WinGet ([packaging/winget/MritunjayPandey.Tildex.yaml](packaging/winget/MritunjayPandey.Tildex.yaml)) definitions are included in `packaging/`.

---

## Features

### Native Desktop Interface & Navigation
- **Custom Title Bar & Menus:** Dedicated **File ▾** menu (`New Note`, `New from Template…`, `Open File…`, `Open Folder…`, inline collapsible `Recent Files`, `Save`, `Save As…`, `Auto-Save` toggle, `Print / Save PDF…`, `Close Tab`, `Exit` with unsaved-changes guard), quick access **Save / Undo / Redo**, and custom window controls.
- **Custom Right-Click Context Menus:** Context-aware menus across the **Editor** (Cut, Copy, Paste with Smart Link Paste, Formatting, AI Rewrite), **Preview** (Copy Selection, Copy Rendered HTML, Jump to Source Line, Print / Save PDF), **Tab Bar** (Close, Close Others, Close Saved, Copy Path, Reveal in Explorer), and **Explorer Sidebar** (Open, Pin/Unpin Note, New File/Folder, Rename, Copy Path, Move to Trash, File Color Labels).
- **Focused Action Toolbar:** Direct 1-click formatting buttons (`H1–H3` dropdown, `Bold`, `Italic`, `Strikethrough`, `Highlight`, `Code`, `Link`, `Bullet List`, `Numbered List`, `Task`, `Quote`, `Code Block`, `Visual Table`), live active-format button highlighting, **Edit / Split / Preview** view switcher, **Sync**, **Inspector**, and **Insert / Export / Tools / Help** dropdowns.
- **Unified Dockable Right Inspector:** Consolidates **Outline**, **Links** (backlinks & `#tags`), **Git**, **History** (snapshots), and **Stats** (writing goals & Pomodoro) with crisp icons.
- **Resizable Explorer Sidebar:** Width persisted (`160px`–`520px`), workspace-scoped **Pinned Notes**, color labels, drag-and-drop move, rename, and Trash recovery.
- **Dual File Pane & Tabs:** Side-by-side editing/viewing, reorderable tabs, session restore, and Searchable Keyboard Shortcuts Cheatsheet (`Ctrl+/` or `F1`).
- **6 UI Themes:** Light, True-Black Dark (`#080808`), Sepia Paper, High Contrast, System, plus custom accent colors and zoom.

### Writing, Toggles & Plain Text (`.txt`)
- **True Formatting Toggles:** Toolbar buttons, floating `SelectionToolbar`, and shortcuts (`Ctrl+B`, `Ctrl+I`, ``Ctrl+` ``, `Ctrl+K`) cleanly toggle inline wrappers (`**`, `_`/`*`, `~~`, `==`, `` ` ``, `^`, `~`) and line prefixes (`#`–`###`, `- `, `1. `, `- [ ] `, `> `) on and off, swap heading/list types cleanly without stacking, and highlight active states live.
- **Smart Link Paste:** Selecting text and pasting a URL automatically formats `[selected](url)` (works via `Ctrl+V` and right-click Paste).
- **Auto-Save:** Optional debounced Auto-Save for files on disk (`Settings → Editor` or **File → Auto-Save**).
- **Markdown & `.txt` Editing:** Plain-text (`.txt`) files open with dedicated plain-text editing, `TXT` explorer badges, status indicator, and optional Markdown preview toggle.
- **Fonts, Color Schemes & Keymaps:** Bundled **JetBrains Mono** + **Inter**, Vivid High-Contrast / Monokai Pro / Solar Amber syntax palettes, **Default / Vim / Emacs** modes, Typewriter scrolling, Focus Mode, Live Preview, Spell Check, Slash Commands (`/`), Snippets, and Find/Replace (`Ctrl+F` / `Ctrl+Shift+F`).

### Preview, Diagrams, Export & Fullscreen Presentation
- **Rich Markdown Rendering:** CommonMark + GFM tables, interactive task checkboxes, footnotes, definitions, collapsibles (`::: details`), `[[TOC]]`, GitHub Callouts (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`), **syntect** syntax-highlighted code blocks, **KaTeX** math, and **Mermaid** diagrams.
- **Native Print & Save PDF…:** Direct Windows WebView2 `PrintToPdf` export via **Save PDF…** (respecting page size, `Narrow`/`Normal`/`Wide` margins, background colors, and zero URL/timestamp footers when disabled) plus OS **Print…** (`@page` margin boxes).
- **Styled Word (`.docx`) Export:** Full OOXML packages with bundled `word/styles.xml`, 1-inch margins, shaded bordered tables, nested indented lists & task markers, styled GitHub callouts/blockquotes, multiline `Consolas` code blocks, strikethrough, and dividers.
- **Other Formats:** Standalone HTML, EPUB (`.epub`), LaTeX (`.tex`), Static HTML Site publisher, and DOCX / HTML / ENEX / TXT import.
- **Fullscreen Presentation Mode:** Launch `---`-delimited slide decks in **true OS fullscreen** with Auto-Fit scaling (`F`), speaker notes (`N`), and keyboard navigation (`←` / `→` / `Space` / `Esc`).

### Built-in Rust MCP Server (AI Integration)
Tildex includes a headless **stdio JSON-RPC 2.0 MCP server** (`2024-11-05`) so AI clients (Claude Desktop, Cursor, Windsurf, VS Code, Antigravity) can read, search, and manage your open Markdown workspace directly:

```powershell
# Start MCP server for a workspace (read & write)
Tildex.exe --mcp "C:\path\to\notes"

# Start MCP server in read-only mode (blocks writes)
Tildex.exe --mcp "C:\path\to\notes" --mcp-readonly
```

Open **Settings → MCP Server (AI Clients)** inside Tildex to copy a ready-to-use `mcpServers.tildex` JSON config for your installed binary and open folder.

| MCP Tool | Purpose |
|---|---|
| `list_notes` | List Markdown and plain-text notes in the workspace |
| `read_note` | Read full UTF-8 content of a note |
| `read_outline` | Extract headings (`level`, `line`, `text`) from a note |
| `search_notes` | Full-text or regex workspace search |
| `get_workspace_graph` | Return note nodes, tags, and `[[wiki-link]]` edges |
| `write_note` | Atomically create or overwrite a workspace note *(disabled with `--mcp-readonly`)* |
| `append_to_daily_note` | Append an entry to `Daily/YYYY-MM-DD.md` *(disabled with `--mcp-readonly`)* |

### Knowledge Graph, Productivity & Security
- **Knowledge Graph & Daily Notes:** Interactive workspace graph, backlinks, `#tag` indexing, `[[wiki-link]]` hover previews, Daily Notes Calendar, Writing Goals, Pomodoro Timer, Version Snapshots, Visual Undo Timeline, and built-in **Git** panel.
- **Hardened Security Model:** Official release pinning + `SHA256SUMS.txt` verification, strict workspace filesystem confinement (`ApprovedPaths`), Web Worker plugin sandbox (`await api.*`), Rust-proxied AI requests, strict CSP & `<iframe>` sandboxing, and **AES-256-GCM** note encryption (`.tildex-enc`).

---

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Bold / Italic / Inline Code | `Ctrl+B` / `Ctrl+I` / ``Ctrl+` `` |
| Insert Link / Smart Link Paste | `Ctrl+K` / `Ctrl+V` (with URL on clipboard + selection) |
| Undo / Redo | `Ctrl+Z` / `Ctrl+Y` |
| Open file / Quick open | `Ctrl+O` / `Ctrl+P` |
| Save / Save as | `Ctrl+S` / `Ctrl+Shift+S` |
| New / Close tab | `Ctrl+T` / `Ctrl+W` |
| Find / Find in folder | `Ctrl+F` / `Ctrl+Shift+F` |
| Command Palette | `Ctrl+Shift+P` |
| Keyboard Shortcuts Cheatsheet | `Ctrl+/` or `F1` |
| Cycle View Mode (Edit / Split / Preview) | `Ctrl+E` |
| Toggle Explorer Sidebar | `Ctrl+\` |
| Zen Mode | `F11` |
| Settings | `Ctrl+Shift+,` |

---

## CLI Options

```text
Tildex.exe .                                 Open directory as workspace
Tildex.exe notes.md                          Open file
Tildex.exe -                                 Read Markdown content from stdin
Tildex.exe --portable                        Use <exe_dir>/data/ for app data
Tildex.exe --mcp <workspace> [--mcp-readonly]
                                             Run headless stdio MCP server
```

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

## Running Tests & Version Bump

```powershell
# Frontend checks, unit tests, and build
cd mdedit
npm run check
npm run test
npm run build

# Rust tests and linter
cd src-tauri
cargo test
cargo clippy --all-targets

# Bump synchronized app version across package.json, Cargo.toml, and tauri.conf.json
node ../scripts/bump-version.mjs patch
```

---

## Author & License

- **Creator:** Mritunjay Pandey ([GitHub](https://github.com/mritunjaylive) · [X (@mritunjaylive)](https://x.com/mritunjaylive) · [mritunjay@mritunjaylive.in](mailto:mritunjay@mritunjaylive.in))
- **License:** MIT
