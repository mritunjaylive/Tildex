import { writable } from "svelte/store";

export type Theme = "light" | "dark" | "system" | "sepia" | "high-contrast";
export type ViewMode = "editor" | "split" | "preview";
export type PreviewStyle = "github" | "serif" | "academic" | "notion" | "newspaper" | "minimal";
export type UiDensity = "comfortable" | "compact";
export type PreviewWidth = "full" | "centered";
export type EditorColorScheme = "vivid" | "monokai" | "solar";
export type KeymapMode = "default" | "vim" | "emacs";
export type FocusScope = "paragraph" | "sentence";

export interface SnippetItem {
  trigger: string;
  expansion: string;
  description?: string;
}

export interface PluginItem {
  id: string;
  name: string;
  enabled: boolean;
  hook: "command" | "onSave";
  code: string;
}

export interface Settings {
  // UI Appearance
  theme: Theme;
  accentColor: string;
  uiDensity: UiDensity;
  uiFontSize: number; // px
  uiZoom: number;     // 75..200 (%)
  frostedSidebar: boolean;
  reducedMotion: boolean;
  showBreadcrumbs: boolean;
  showMinimap: boolean;
  viewMode: ViewMode;
  previewStyle: PreviewStyle;
  previewWidth: PreviewWidth;
  sidebarVisible: boolean;
  sidebarWidth: number;     // px
  ribbonLabels: boolean;    // show label text below ribbon icons
  zenMode: boolean;

  // Editor Appearance & Behavior
  editorColorScheme: EditorColorScheme;
  fontSize: number;         // px
  lineHeight: number;       // unitless
  fontFamily: string;
  fontLigatures: boolean;
  tabSize: number;          // 2 or 4
  highlightActiveLine: boolean;
  editorWidth: number;      // % of the split
  wordWrap: boolean;
  lineNumbers: boolean;
  typewriterMode: boolean;
  focusMode: boolean;
  focusScope: FocusScope;
  livePreview: boolean;
  spellCheck: boolean;
  scrollSync: boolean;
  autoSave: boolean;
  autoSaveDelayMs: number;
  keymapMode: KeymapMode;
  vimMode?: boolean;        // legacy alias preserved during migration
  customCss: string;

  // Productivity, Writing & Organization
  dailyWordGoal: number;
  docWordGoal: number;
  savedWorkspaces: string[];
  pinnedFiles: string[];
  fileColors: Record<string, string>;
  customDictionary: string[];
  customShortcuts: Record<string, string>;
  snippets: SnippetItem[];
  cloudSyncFolder: string;

  // AI Assistant
  aiBaseUrl: string;
  aiApiKey: string;
  aiModel: string;

  // Plugins / Automation Hooks
  plugins: PluginItem[];
}

export const DEFAULT_EDITOR_FONT =
  "'JetBrains Mono Variable', 'JetBrains Mono', 'Cascadia Code', 'Fira Code', Consolas, monospace";

const LEGACY_EDITOR_FONT = "'Segoe UI', system-ui, sans-serif";

const DEFAULT_SNIPPETS: SnippetItem[] = [
  { trigger: ";sig", expansion: "— Written in Tildex", description: "Signature" },
  { trigger: ";todo", expansion: "- [ ] ", description: "Task checkbox" },
  { trigger: ";meta", expansion: "---\ntitle: Untitled\ndate: \ntags: \n---\n", description: "YAML front-matter" },
];

const DEFAULTS: Settings = {
  theme: "system",
  accentColor: "#3b82f6",
  uiDensity: "comfortable",
  uiFontSize: 13,
  uiZoom: 100,
  frostedSidebar: false,
  reducedMotion: false,
  showBreadcrumbs: true,
  showMinimap: false,
  viewMode: "split",
  previewStyle: "github",
  previewWidth: "full",
  sidebarVisible: true,
  sidebarWidth: 240,
  ribbonLabels: false,
  zenMode: false,

  editorColorScheme: "vivid",
  fontSize: 14,
  lineHeight: 1.65,
  fontFamily: DEFAULT_EDITOR_FONT,
  fontLigatures: true,
  tabSize: 2,
  highlightActiveLine: true,
  editorWidth: 50,
  wordWrap: true,
  lineNumbers: true,
  typewriterMode: false,
  focusMode: false,
  focusScope: "paragraph",
  livePreview: false,
  spellCheck: true,
  scrollSync: true,
  autoSave: false,
  autoSaveDelayMs: 1500,
  keymapMode: "default",
  customCss: "",

  dailyWordGoal: 500,
  docWordGoal: 1000,
  savedWorkspaces: [],
  pinnedFiles: [],
  fileColors: {},
  customDictionary: ["Tildex", "Markdown", "CodeMirror", "KaTeX", "Mermaid"],
  customShortcuts: {},
  snippets: DEFAULT_SNIPPETS,
  cloudSyncFolder: "",

  aiBaseUrl: "http://localhost:11434/v1",
  aiApiKey: "",
  aiModel: "llama3.2",

  plugins: [],
};

const SETTINGS_KEY = "tildex_settings";
const LEGACY_SETTINGS_KEY = "mdedit_settings";

function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(SETTINGS_KEY) ?? localStorage.getItem(LEGACY_SETTINGS_KEY);
    if (raw) {
      const parsed = JSON.parse(raw);
      if (!parsed.fontFamily || parsed.fontFamily === LEGACY_EDITOR_FONT) {
        parsed.fontFamily = DEFAULT_EDITOR_FONT;
      }
      if (!parsed.keymapMode && parsed.vimMode) {
        parsed.keymapMode = "vim";
      }
      return { ...DEFAULTS, ...parsed };
    }
  } catch {
    // ignore parse errors
  }
  return { ...DEFAULTS };
}

function createSettingsStore() {
  const { subscribe, set, update } = writable<Settings>(loadSettings());

  function persist(s: Settings) {
    try {
      localStorage.setItem(SETTINGS_KEY, JSON.stringify(s));
    } catch {
      // ignore quota errors
    }
  }

  return {
    subscribe,
    set(s: Settings) {
      persist(s);
      set(s);
    },
    update(fn: (s: Settings) => Settings) {
      update((s) => {
        const next = fn(s);
        persist(next);
        return next;
      });
    },
    reset() {
      persist(DEFAULTS);
      set({ ...DEFAULTS });
    },
  };
}

export const settings = createSettingsStore();
