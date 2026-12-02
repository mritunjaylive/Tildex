import type { PluginItem } from "./stores/settings";
import { toast } from "./stores/toast";

export interface PluginApiContext {
  getContent: () => string;
  setContent: (text: string) => void;
  insertText: (text: string) => void;
  getFilePath: () => string | null;
  notify: (msg: string) => void;
}

const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor as new (
  ...args: string[]
) => (...args: unknown[]) => Promise<unknown>;

export async function runPluginCode(plugin: PluginItem, ctx: PluginApiContext): Promise<void> {
  const api = Object.freeze({
    getContent: ctx.getContent,
    setContent: ctx.setContent,
    insertText: ctx.insertText,
    getFilePath: ctx.getFilePath,
    notify: ctx.notify,
  });

  const fn = new AsyncFunction("api", `"use strict";\n${plugin.code}`);
  await fn(api);
}

export async function runOnSavePlugins(plugins: PluginItem[], ctx: PluginApiContext): Promise<void> {
  for (const plugin of plugins) {
    if (!plugin.enabled || plugin.hook !== "onSave") continue;
    try {
      await runPluginCode(plugin, ctx);
    } catch (e) {
      toast.error(`Plugin "${plugin.name}" failed: ${e}`);
    }
  }
}
