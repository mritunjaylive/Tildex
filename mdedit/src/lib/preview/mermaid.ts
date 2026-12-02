/**
 * Mermaid diagram rendering — lazy-loaded only when a mermaid block is present.
 */

let mermaidLoaded = false;
let mermaidApi: typeof import("mermaid") | null = null;
let diagramCounter = 0;
let currentTheme: "default" | "dark" | null = null;

// Cache: `${theme}::${source}` → rendered SVG
const svgCache = new Map<string, string>();

async function ensureMermaid(theme: "default" | "dark") {
  if (!mermaidLoaded) {
    mermaidApi = await import("mermaid");
    mermaidLoaded = true;
  }
  if (currentTheme !== theme) {
    mermaidApi!.default.initialize({
      startOnLoad: false,
      theme,
      securityLevel: "strict",
    });
    currentTheme = theme;
  }
}

/**
 * Find all <pre><code class="language-mermaid"> blocks in the container
 * and replace them with rendered SVGs.
 */
export async function renderMermaid(container: HTMLElement, isDark: boolean): Promise<void> {
  const codeBlocks = container.querySelectorAll<HTMLElement>(
    'pre.code-block.language-mermaid, pre code.language-mermaid, [class*="language-mermaid"]'
  );
  const mermaidBlocks = container.querySelectorAll<HTMLElement>("mermaid-block");
  const all = [...codeBlocks, ...mermaidBlocks];
  if (all.length === 0) return;

  const theme = isDark ? "dark" : "default";
  await ensureMermaid(theme);
  if (!mermaidApi) return;

  for (const el of all) {
    const source = (el.dataset.source
      ? decodeURIComponent(el.dataset.source)
      : el.textContent ?? ""
    ).trim();

    if (!source) continue;

    const cacheKey = `${theme}::${source}`;

    if (svgCache.has(cacheKey)) {
      const wrapper = document.createElement("div");
      wrapper.className = "mermaid-diagram";
      wrapper.dataset.mermaidSource = source;
      wrapper.innerHTML = svgCache.get(cacheKey)!;
      el.closest("pre")?.replaceWith(wrapper) ?? el.replaceWith(wrapper);
      continue;
    }

    try {
      const id = `mermaid-${++diagramCounter}`;
      const { svg } = await mermaidApi.default.render(id, source);
      svgCache.set(cacheKey, svg);
      const wrapper = document.createElement("div");
      wrapper.className = "mermaid-diagram";
      wrapper.dataset.mermaidSource = source;
      wrapper.innerHTML = svg;
      el.closest("pre")?.replaceWith(wrapper) ?? el.replaceWith(wrapper);
    } catch (e) {
      const err = document.createElement("pre");
      err.className = "mermaid-error";
      err.textContent = `Mermaid error: ${e}`;
      el.closest("pre")?.replaceWith(err) ?? el.replaceWith(err);
    }
  }
}

/**
 * Re-render already-mounted `.mermaid-diagram` elements in a specific theme (e.g. light paper for print).
 */
export async function rethemeMermaid(container: HTMLElement, isDark: boolean): Promise<void> {
  const diagrams = container.querySelectorAll<HTMLElement>(".mermaid-diagram[data-mermaid-source]");
  if (diagrams.length === 0) return;

  const theme = isDark ? "dark" : "default";
  await ensureMermaid(theme);
  if (!mermaidApi) return;

  for (const wrapper of diagrams) {
    const source = wrapper.dataset.mermaidSource;
    if (!source) continue;
    const cacheKey = `${theme}::${source}`;
    if (svgCache.has(cacheKey)) {
      wrapper.innerHTML = svgCache.get(cacheKey)!;
      continue;
    }
    try {
      const id = `mermaid-${++diagramCounter}`;
      const { svg } = await mermaidApi.default.render(id, source);
      svgCache.set(cacheKey, svg);
      wrapper.innerHTML = svg;
    } catch {
      // Preserve previous diagram on transient error
    }
  }
}
