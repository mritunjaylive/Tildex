import { writable } from "svelte/store";

export type Theme = "light" | "dark" | "system";
export type ViewMode = "editor" | "split" | "preview";
export type PreviewStyle = "github" | "serif";
export type UiDensity = "comfortable" | "compact";
export type PreviewWidth = "full" | "centered";
export type EditorColorScheme = "vivid" | "monokai" | "solar";

export interface Settings {
  // UI Appearance
  theme: Theme;
  accentColor: string;
  uiDensity: UiDensity;
  uiFontSize: number;       // px
  viewMode: ViewMode;
  previewStyle: PreviewStyle;
  previewWidth: PreviewWidth;
  sidebarVisible: boolean;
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
  vimMode: boolean;
  customCss: string;
}

export const DEFAULT_EDITOR_FONT =
  "'JetBrains Mono Variable', 'JetBrains Mono', 'Cascadia Code', 'Fira Code', Consolas, monospace";

const LEGACY_EDITOR_FONT = "'Segoe UI', system-ui, sans-serif";

const DEFAULTS: Settings = {
  theme: "system",
  accentColor: "#3b82f6",
  uiDensity: "comfortable",
  uiFontSize: 13,
  viewMode: "split",
  previewStyle: "github",
  previewWidth: "full",
  sidebarVisible: true,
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
  vimMode: false,
  customCss: "",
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
