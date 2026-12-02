/**
 * Session persistence — saves and restores open tabs and workspace folder
 * across app restarts using localStorage.
 */

export interface SessionTab {
  id: string;
  filePath: string | null;
  title: string;
  content?: string;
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
    // Persist metadata only; unsaved content uses .tildex_recovery_* recovery files on disk
    const slimTabs: SessionTab[] = session.tabs.map((t) => ({
      id: t.id,
      filePath: t.filePath,
      title: t.title,
    }));
    localStorage.setItem(KEY, JSON.stringify({
      tabs: slimTabs,
      activeTabId: session.activeTabId,
      workspaceFolder: session.workspaceFolder,
    }));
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
