import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

export interface WikiLinkRef {
  target: string;
  line_number: number;
  line_text: String & string;
}

export interface NoteIndexEntry {
  path: string;
  name: string;
  relative_path: string;
  tags: string[];
  wiki_links: WikiLinkRef[];
}

export interface WorkspaceIndexState {
  notes: NoteIndexEntry[];
  loading: boolean;
}

const initialState: WorkspaceIndexState = { notes: [], loading: false };

function createWorkspaceIndexStore() {
  const { subscribe, set, update } = writable<WorkspaceIndexState>(initialState);

  return {
    subscribe,
    async refresh(folderPath: string | null) {
      if (!folderPath) {
        set({ notes: [], loading: false });
        return;
      }
      update((s) => ({ ...s, loading: true }));
      try {
        const res = await invoke<{ notes: NoteIndexEntry[] }>("build_workspace_index", {
          folder: folderPath,
        });
        set({ notes: res.notes, loading: false });
      } catch {
        set({ notes: [], loading: false });
      }
    },
    clear() {
      set({ notes: [], loading: false });
    },
  };
}

export const workspaceIndex = createWorkspaceIndexStore();

export function findBacklinks(
  notes: NoteIndexEntry[],
  activeFilePath: string | null | undefined,
  activeTitle: string
): { source: NoteIndexEntry; line_number: number; line_text: string }[] {
  const targetName = (activeFilePath
    ? activeFilePath.split(/[\\/]/).pop()?.replace(/\.(md|markdown|mdown)$/i, "")
    : activeTitle.replace(/\.(md|markdown|mdown)$/i, "")) ?? "";
  const normTarget = targetName.trim().toLowerCase();
  if (!normTarget) return [];

  const matches: { source: NoteIndexEntry; line_number: number; line_text: string }[] = [];
  for (const note of notes) {
    if (activeFilePath && note.path === activeFilePath) continue;
    for (const ref of note.wiki_links) {
      const refClean = ref.target.replace(/\.(md|markdown|mdown)$/i, "").trim().toLowerCase();
      if (refClean === normTarget) {
        matches.push({
          source: note,
          line_number: ref.line_number,
          line_text: ref.line_text,
        });
      }
    }
  }
  return matches;
}

export function collectTagGroups(
  notes: NoteIndexEntry[]
): { tag: string; notes: NoteIndexEntry[] }[] {
  const map = new Map<string, NoteIndexEntry[]>();
  for (const note of notes) {
    for (const tag of note.tags) {
      let arr = map.get(tag);
      if (!arr) {
        arr = [];
        map.set(tag, arr);
      }
      arr.push(note);
    }
  }
  return Array.from(map.entries())
    .map(([tag, list]) => ({ tag, notes: list }))
    .sort((a, b) => b.notes.length - a.notes.length || a.tag.localeCompare(b.tag));
}
