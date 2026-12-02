import { writable, derived, get } from "svelte/store";

export interface Tab {
  id: string;
  filePath: string | null; // null = unsaved new file
  title: string;
  content: string;
  savedContent: string; // last saved state for dirty checking
  isDirty: boolean;
}

function createTabsStore() {
  let nextId = 1;

  function makeTab(partial?: Partial<Tab>): Tab {
    const id = `tab-${nextId++}`;
    return {
      id,
      filePath: null,
      title: "Untitled",
      content: "",
      savedContent: "",
      isDirty: false,
      ...partial,
    };
  }

  const initialTab = makeTab();
  const { subscribe, set, update } = writable<Tab[]>([initialTab]);
  const activeTabId = writable<string>(initialTab.id);

  return {
    subscribe,
    activeTabId,

    /** Open a new empty tab */
    newTab() {
      const tab = makeTab();
      update((tabs) => [...tabs, tab]);
      activeTabId.set(tab.id);
      return tab;
    },

    /** Open starter / template content cleanly without flagging dirty until edited */
    openTemplate(title: string, content: string, replaceEmptyUntitled = false) {
      const current = get({ subscribe });
      const activeId = get(activeTabId);
      if (
        replaceEmptyUntitled &&
        current.length === 1 &&
        !current[0].filePath &&
        !current[0].content &&
        current[0].id === activeId
      ) {
        const updatedTab: Tab = {
          ...current[0],
          title,
          content,
          savedContent: content,
          isDirty: false,
        };
        set([updatedTab]);
        return updatedTab;
      }

      const tab = makeTab({
        title,
        content,
        savedContent: content,
        isDirty: false,
      });
      update((tabs) => [...tabs, tab]);
      activeTabId.set(tab.id);
      return tab;
    },

    /** Open a file in a tab (or switch to existing tab for this file) */
    openFile(filePath: string, content: string) {
      let existing: Tab | undefined;
      update((tabs) => {
        existing = tabs.find((t) => t.filePath === filePath);
        return tabs;
      });

      if (existing) {
        activeTabId.set(existing.id);
        return existing;
      }

      const title = filePath.split(/[\\/]/).pop() ?? filePath;
      const tab = makeTab({
        filePath,
        title,
        content,
        savedContent: content,
        isDirty: false,
      });

      update((tabs) => [...tabs, tab]);
      activeTabId.set(tab.id);
      return tab;
    },

    /** Update the content of a tab */
    updateContent(tabId: string, content: string) {
      update((tabs) => {
        const idx = tabs.findIndex((t) => t.id === tabId);
        if (idx === -1 || tabs[idx].content === content) return tabs;
        const next = tabs.slice();
        const t = next[idx];
        next[idx] = { ...t, content, isDirty: content !== t.savedContent };
        return next;
      });
    },

    /** Reorder a tab from one index to another */
    reorderTab(fromIndex: number, toIndex: number) {
      if (fromIndex === toIndex) return;
      update((tabs) => {
        if (
          fromIndex < 0 ||
          fromIndex >= tabs.length ||
          toIndex < 0 ||
          toIndex >= tabs.length
        ) {
          return tabs;
        }
        const next = tabs.slice();
        const [moved] = next.splice(fromIndex, 1);
        next.splice(toIndex, 0, moved);
        return next;
      });
    },

    /** Mark a tab as saved */
    markSaved(tabId: string, filePath: string) {
      update((tabs) =>
        tabs.map((t) => {
          if (t.id !== tabId) return t;
          const title = filePath.split(/[\\/]/).pop() ?? filePath;
          return {
            ...t,
            filePath,
            title,
            savedContent: t.content,
            isDirty: false,
          };
        })
      );
    },

    /** Update tab filePath(s) when a file or directory is renamed */
    renamePath(oldPath: string, newPath: string, isDir: boolean) {
      update((tabs) =>
        tabs.map((t) => {
          if (!t.filePath) return t;
          if (!isDir && t.filePath === oldPath) {
            const title = newPath.split(/[\\/]/).pop() ?? newPath;
            return { ...t, filePath: newPath, title };
          }
          if (isDir) {
            const normOld = oldPath.replace(/[\\/]+$/, "");
            const prefixSlash = normOld + "/";
            const prefixBack = normOld + "\\";
            if (t.filePath.startsWith(prefixSlash) || t.filePath.startsWith(prefixBack)) {
              const updated = newPath.replace(/[\\/]+$/, "") + t.filePath.slice(normOld.length);
              const title = updated.split(/[\\/]/).pop() ?? updated;
              return { ...t, filePath: updated, title };
            }
          }
          return t;
        })
      );
    },

    /** Handle a deleted file or directory on open tabs */
    handleDeletedPath(targetPath: string, isDir: boolean) {
      const currentTabs = get({ subscribe });
      const matches = (fp: string | null) => {
        if (!fp) return false;
        if (!isDir) return fp === targetPath;
        const norm = targetPath.replace(/[\\/]+$/, "");
        return fp === norm || fp.startsWith(norm + "/") || fp.startsWith(norm + "\\");
      };

      const toClose: string[] = [];
      update((tabs) =>
        tabs.map((t) => {
          if (!matches(t.filePath)) return t;
          if (!t.isDirty) {
            toClose.push(t.id);
            return t;
          }
          return { ...t, filePath: null, isDirty: true };
        })
      );
      for (const id of toClose) {
        this.closeTab(id);
      }
    },

    /** Close a tab */
    closeTab(tabId: string) {
      const currentTabs = get({ subscribe });
      const currentActiveId = get(activeTabId);

      const idx = currentTabs.findIndex((t) => t.id === tabId);
      const filtered = currentTabs.filter((t) => t.id !== tabId);

      if (filtered.length === 0) {
        const fresh = makeTab();
        set([fresh]);
        activeTabId.set(fresh.id);
        return;
      }

      set(filtered);

      if (currentActiveId === tabId) {
        const newActive = filtered[Math.min(idx, filtered.length - 1)];
        activeTabId.set(newActive.id);
      }
    },

    /** Get the active tab */
    getActive(): Tab | undefined {
      const tabs = get({ subscribe });
      const id = get(activeTabId);
      return tabs.find((t) => t.id === id);
    },
  };
}

export const tabsStore = createTabsStore();
export const activeTabId = tabsStore.activeTabId;
