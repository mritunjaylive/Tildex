import { invoke } from "@tauri-apps/api/core";
import { patchPreview } from "./patcher";
import { renderMath } from "./math";
import { renderMermaid } from "./mermaid";
import {
  enhanceCodeBlocks,
  enhanceCheckboxes,
  enhanceHeadingsAndToc,
  resolvePreviewImages,
} from "./enhance";

export interface RenderedBlock {
  index: number;
  line_start: number;
  line_end: number;
  html: string;
}

export interface RenderResponse {
  doc_id: string;
  version: number;
  blocks: RenderedBlock[];
  full: boolean;
}

/** Last accepted render version per doc */
const versionMap = new Map<string, number>();

/** Whether the app is in dark mode (set externally) */
let _isDark = false;
export function setDarkMode(dark: boolean) { _isDark = dark; }

/**
 * Full render — first load or tab switch.
 */
export async function renderFull(
  docId: string,
  source: string,
  version: number,
  previewEl: HTMLElement,
  filePath?: string | null
): Promise<void> {
  const resp = await invoke<RenderResponse>("render_markdown", {
    req: { doc_id: docId, source, version },
  });

  const last = versionMap.get(docId) ?? -1;
  if (resp.version <= last) return;
  versionMap.set(docId, resp.version);

  patchPreview(previewEl, resp.blocks, true);
  await postProcess(previewEl, filePath);
}

/**
 * Incremental render — keystroke path.
 */
export async function renderIncremental(
  docId: string,
  source: string,
  version: number,
  previewEl: HTMLElement,
  filePath?: string | null
): Promise<void> {
  const resp = await invoke<RenderResponse>("render_blocks", {
    req: { doc_id: docId, source, version },
  });

  const last = versionMap.get(docId) ?? -1;
  if (resp.version <= last) return;
  versionMap.set(docId, resp.version);

  if (resp.blocks.length > 0) {
    patchPreview(previewEl, resp.blocks, false);
    await postProcess(previewEl, filePath);
  }
}

/** Run KaTeX, Mermaid, code headers, interactive checkboxes, and local image resolution */
async function postProcess(previewEl: HTMLElement, filePath?: string | null): Promise<void> {
  await Promise.all([
    renderMath(previewEl),
    renderMermaid(previewEl, _isDark),
  ]);
  enhanceHeadingsAndToc(previewEl);
  enhanceCodeBlocks(previewEl);
  enhanceCheckboxes(previewEl);
  resolvePreviewImages(previewEl, filePath);
}
