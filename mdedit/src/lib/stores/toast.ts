import { writable } from "svelte/store";

export type ToastKind = "info" | "success" | "warning" | "error";

export interface ToastItem {
  id: number;
  message: string;
  kind: ToastKind;
  actionLabel?: string;
  onAction?: () => void;
}

function createToastStore() {
  let nextId = 1;
  const { subscribe, update } = writable<ToastItem[]>([]);

  function dismiss(id: number) {
    update((items) => items.filter((t) => t.id !== id));
  }

  function show(
    message: string,
    kind: ToastKind = "info",
    opts?: { duration?: number; actionLabel?: string; onAction?: () => void }
  ) {
    const id = nextId++;
    const item: ToastItem = {
      id,
      message,
      kind,
      actionLabel: opts?.actionLabel,
      onAction: opts?.onAction,
    };
    update((items) => [...items.slice(-4), item]);
    const duration = opts?.duration ?? (kind === "error" ? 6000 : opts?.actionLabel ? 8000 : 3200);
    if (duration > 0) {
      setTimeout(() => dismiss(id), duration);
    }
    return id;
  }

  return {
    subscribe,
    dismiss,
    info: (msg: string, opts?: { duration?: number; actionLabel?: string; onAction?: () => void }) =>
      show(msg, "info", opts),
    success: (msg: string, opts?: { duration?: number; actionLabel?: string; onAction?: () => void }) =>
      show(msg, "success", opts),
    warning: (msg: string, opts?: { duration?: number; actionLabel?: string; onAction?: () => void }) =>
      show(msg, "warning", opts),
    error: (msg: string, opts?: { duration?: number; actionLabel?: string; onAction?: () => void }) =>
      show(msg, "error", opts),
  };
}

export const toast = createToastStore();
