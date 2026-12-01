/**
 * Session persistence — saves and restores open tabs and workspace folder
 * across app restarts using localStorage.
 */

export interface SessionTab {
  id: string;
  filePath: string | null;
  title: string;
  content: string;
}

export interface Session {
  tabs: SessionTab[];
  activeTabId: string;
  workspaceFolder: string | null;
}

const KEY = "tildex_session";
const LEGACY_KEY = "mdedit_session";

export function saveSession(session: Session): void {
  try {
    // Don't store content for file-backed tabs to avoid hitting localStorage quota
    const slimTabs = session.tabs.map(t => ({
      ...t,
      content: t.filePath ? "" : t.content,
    }));
    localStorage.setItem(KEY, JSON.stringify({ ...session, tabs: slimTabs }));
  } catch {
    // Ignore quota errors
  }
}

export function loadSession(): Session | null {
  try {
    const raw = localStorage.getItem(KEY) ?? localStorage.getItem(LEGACY_KEY);
    if (!raw) return null;
    return JSON.parse(raw) as Session;
  } catch {
    return null;
  }
}

export function clearSession(): void {
  try {
    localStorage.removeItem(KEY);
    localStorage.removeItem(LEGACY_KEY);
  } catch {
    // ignore
  }
}
