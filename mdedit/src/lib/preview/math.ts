/**
 * KaTeX math rendering — lazy-loaded on first use.
 * Processes $...$ inline and $$...$$ block math in the preview DOM.
 */

let katexLoaded = false;
let katex: typeof import("katex") | null = null;

async function ensureKaTeX() {
  if (katexLoaded) return;
  katex = await import("katex");
  katexLoaded = true;
}

/**
 * Pre-process markdown source to protect math from the markdown parser.
 * Wraps math regions in <math-inline> and <math-block> placeholders.
 */
export function preprocessMath(source: string): string {
  // Block math: $$...$$
  source = source.replace(/\$\$([^$]+?)\$\$/gs, (_, inner) => {
    return `<math-block data-tex="${encodeURIComponent(inner.trim())}"></math-block>`;
  });
  // Inline math: $...$ (not $$)
  source = source.replace(/(?<!\$)\$([^$\n]+?)\$(?!\$)/g, (_, inner) => {
    return `<math-inline data-tex="${encodeURIComponent(inner.trim())}"></math-inline>`;
  });
  return source;
}

/**
 * Post-process the preview container: render any math placeholders using KaTeX.
 */
export async function renderMath(container: HTMLElement): Promise<void> {
  const inlineEls = container.querySelectorAll<HTMLElement>("math-inline");
  const blockEls = container.querySelectorAll<HTMLElement>("math-block");

  if (inlineEls.length === 0 && blockEls.length === 0) return;

  await ensureKaTeX();
  if (!katex) return;

  for (const el of inlineEls) {
    const tex = decodeURIComponent(el.dataset.tex ?? "");
    try {
      const span = document.createElement("span");
      span.className = "math-inline";
      span.innerHTML = katex.renderToString(tex, { displayMode: false, throwOnError: false });
      el.replaceWith(span);
    } catch {
      el.textContent = `$${tex}$`;
    }
  }

  for (const el of blockEls) {
    const tex = decodeURIComponent(el.dataset.tex ?? "");
    try {
      const div = document.createElement("div");
      div.className = "math-block";
      div.innerHTML = katex.renderToString(tex, { displayMode: true, throwOnError: false });
      el.replaceWith(div);
    } catch {
      el.textContent = `$$${tex}$$`;
    }
  }
}
