/**
 * KaTeX math rendering — lazy-loaded on first use.
 * Processes $...$ inline and $$...$$ block math in the preview DOM.
 */

let katexLoaded = false;
let katex: typeof import("katex") | null = null;

async function ensureKaTeX() {
  if (katexLoaded) return;
  const [mod] = await Promise.all([
    import("katex"),
    import("katex/dist/katex.min.css"),
  ]);
  katex = mod;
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

function readTexAttr(el: HTMLElement): string {
  const raw = el.dataset.tex ?? "";
  if (el.tagName.toLowerCase().startsWith("math-")) {
    try {
      return decodeURIComponent(raw);
    } catch {
      return raw;
    }
  }
  return raw;
}

/**
 * Post-process the preview container: render any math placeholders using KaTeX.
 */
export async function renderMath(container: HTMLElement): Promise<void> {
  const inlineEls = container.querySelectorAll<HTMLElement>(
    "span.math-inline[data-tex]:not([data-math-rendered]), math-inline"
  );
  const blockEls = container.querySelectorAll<HTMLElement>(
    "div.math-block[data-tex]:not([data-math-rendered]), math-block"
  );

  if (inlineEls.length === 0 && blockEls.length === 0) return;

  await ensureKaTeX();
  if (!katex) return;

  for (const el of inlineEls) {
    const tex = readTexAttr(el);
    try {
      const span = document.createElement("span");
      span.className = "math-inline";
      span.dataset.mathRendered = "1";
      span.innerHTML = katex.renderToString(tex, { displayMode: false, throwOnError: false });
      el.replaceWith(span);
    } catch {
      el.textContent = `$${tex}$`;
    }
  }

  for (const el of blockEls) {
    const tex = readTexAttr(el);
    try {
      const div = document.createElement("div");
      div.className = "math-block";
      div.dataset.mathRendered = "1";
      div.innerHTML = katex.renderToString(tex, { displayMode: true, throwOnError: false });
      el.replaceWith(div);
    } catch {
      el.textContent = `$$${tex}$$`;
    }
  }
}
