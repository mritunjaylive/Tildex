import { writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";

export interface DirEntry {
  name: string;
  path: string;
  is_dir: boolean;
  is_markdown: boolean;
  is_text?: boolean;
}

export interface WorkspaceState {
  folderPath: string | null;
  entries: DirEntry[];
  loading: boolean;
}

function createWorkspaceStore() {
  const { subscribe, set, update } = writable<WorkspaceState>({
    folderPath: null,
    entries: [],
    loading: false,
  });

  return {
    subscribe,
    async openFolder(path: string) {
      update((s) => ({ ...s, folderPath: path, loading: true }));
      try {
        await invoke("set_approved_workspace", { path });
        const entries = await invoke<DirEntry[]>("list_directory", { path });
        set({ folderPath: path, entries, loading: false });
      } catch (e) {
        update((s) => ({ ...s, loading: false }));
        console.error("Failed to list directory", e);
      }
    },
    async refresh() {
      let currentPath: string | null = null;
      subscribe((s) => {
        currentPath = s.folderPath;
      })();
      if (currentPath) {
        await this.openFolder(currentPath);
      }
    },
    close() {
      invoke("set_approved_workspace", { path: null }).catch(() => {});
      set({ folderPath: null, entries: [], loading: false });
    },
    async loadSubdir(path: string): Promise<DirEntry[]> {
      try {
        return await invoke<DirEntry[]>("list_directory", { path });
      } catch {
        return [];
      }
    },
  };
}

export const workspace = createWorkspaceStore();
