import type { PluginItem } from "./stores/settings";

export interface PluginApiContext {
  getContent: () => string;
  setContent: (text: string) => void;
  insertText: (text: string) => void;
  getFilePath: () => string | null;
  notify: (msg: string) => void;
}

const PLUGIN_TIMEOUT_MS = 5000;

function buildSandboxWorkerSource(userCode: string): string {
  return `"use strict";
for (const k of ["fetch", "XMLHttpRequest", "WebSocket", "EventSource", "indexedDB", "caches", "importScripts", "openDatabase"]) {
  try {
    Object.defineProperty(self, k, { value: undefined, writable: false, configurable: false });
  } catch {
    try { self[k] = undefined; } catch {}
  }
}

const pending = new Map();
let rpcSeq = 0;

function callHost(method, args) {
  return new Promise((resolve, reject) => {
    const id = ++rpcSeq;
    pending.set(id, { resolve, reject });
    self.postMessage({ type: "rpc", id, method, args });
  });
}

self.addEventListener("error", (ev) => {
  self.postMessage({ type: "error", error: ev.message || "Plugin syntax/runtime error" });
});

self.addEventListener("message", async (ev) => {
  const msg = ev.data;
  if (!msg) return;
  if (msg.type === "rpc-res") {
    const waiter = pending.get(msg.id);
    if (waiter) {
      pending.delete(msg.id);
      if (msg.error) waiter.reject(new Error(msg.error));
      else waiter.resolve(msg.result);
    }
    return;
  }
  if (msg.type !== "run") return;

  const api = Object.freeze({
    getContent: () => callHost("getContent", []),
    setContent: (text) => callHost("setContent", [String(text ?? "")]),
    insertText: (text) => callHost("insertText", [String(text ?? "")]),
    getFilePath: () => callHost("getFilePath", []),
    notify: (m) => callHost("notify", [String(m ?? "")]),
  });

  try {
    await (async function (api, window, document, fetch, XMLHttpRequest, WebSocket, EventSource, indexedDB, caches, importScripts) {
${userCode}
    })(api, undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined, undefined);
    self.postMessage({ type: "done" });
  } catch (err) {
    self.postMessage({ type: "error", error: err && err.message ? err.message : String(err) });
  }
});
`;
}

export async function runPluginCode(plugin: PluginItem, ctx: PluginApiContext): Promise<void> {
  if (typeof Worker === "undefined" || typeof Blob === "undefined" || typeof URL === "undefined") {
    throw new Error("Sandboxed plugin execution requires Web Worker support.");
  }

  const blob = new Blob([buildSandboxWorkerSource(plugin.code)], { type: "text/javascript" });
  const blobUrl = URL.createObjectURL(blob);
  const worker = new Worker(blobUrl);

  return new Promise<void>((resolve, reject) => {
    let settled = false;
    const cleanup = () => {
      clearTimeout(timer);
      try {
        worker.terminate();
      } catch {}
      URL.revokeObjectURL(blobUrl);
    };

    const fail = (err: Error) => {
      if (settled) return;
      settled = true;
      cleanup();
      reject(err);
    };

    const succeed = () => {
      if (settled) return;
      settled = true;
      cleanup();
      resolve();
    };

    const timer = setTimeout(() => {
      fail(new Error(`Plugin "${plugin.name}" timed out after ${PLUGIN_TIMEOUT_MS / 1000}s.`));
    }, PLUGIN_TIMEOUT_MS);

    worker.onerror = (ev) => {
      fail(new Error(ev.message || `Plugin "${plugin.name}" failed.`));
    };

    worker.onmessage = (ev) => {
      const msg = ev.data;
      if (!msg) return;
      if (msg.type === "done") {
        succeed();
        return;
      }
      if (msg.type === "error") {
        fail(new Error(String(msg.error || "Unknown plugin error")));
        return;
      }
      if (msg.type === "rpc") {
        try {
          let result: unknown = undefined;
          const args = Array.isArray(msg.args) ? msg.args : [];
          switch (msg.method) {
            case "getContent":
              result = ctx.getContent();
              break;
            case "setContent":
              ctx.setContent(String(args[0] ?? ""));
              break;
            case "insertText":
              ctx.insertText(String(args[0] ?? ""));
              break;
            case "getFilePath":
              result = ctx.getFilePath();
              break;
            case "notify":
              ctx.notify(String(args[0] ?? ""));
              break;
            default:
              throw new Error(`Unsupported plugin API method: ${msg.method}`);
          }
          worker.postMessage({ type: "rpc-res", id: msg.id, result });
        } catch (err) {
          worker.postMessage({
            type: "rpc-res",
            id: msg.id,
            error: err instanceof Error ? err.message : String(err),
          });
        }
      }
    };

    worker.postMessage({ type: "run" });
  });
}

export async function runOnSavePlugins(plugins: PluginItem[], ctx: PluginApiContext): Promise<void> {
  for (const plg of plugins) {
    if (!plg.enabled || plg.hook !== "onSave") continue;
    try {
      await runPluginCode(plg, ctx);
    } catch (e) {
      ctx.notify(`Plugin "${plg.name}" error: ${e}`);
    }
  }
}
