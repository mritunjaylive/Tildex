import type { RenderedBlock } from "./renderer";

/**
 * Patch the preview DOM with new/changed blocks.
 *
 * Strategy:
 * - Full render: replace entire innerHTML with block sections.
 * - Incremental: update only the changed block sections in place.
 *
 * Each block is wrapped in a <section> with data attributes for scroll sync.
 */
export function patchPreview(
  container: HTMLElement,
  blocks: RenderedBlock[],
  full: boolean
) {
  if (full) {
    // Build the full set of sections
    const html = blocks
      .map((b) => blockToSection(b))
      .join("\n");
    container.innerHTML = html;
    return;
  }

  // Incremental: find and replace each changed block's section
  for (const block of blocks) {
    const existing = container.querySelector<HTMLElement>(
      `[data-block-index="${block.index}"]`
    );

    const newSection = document.createElement("section");
    newSection.dataset.blockIndex = String(block.index);
    newSection.dataset.lineStart = String(block.line_start);
    newSection.dataset.lineEnd = String(block.line_end);
    newSection.innerHTML = block.html;

    if (existing) {
      container.replaceChild(newSection, existing);
    } else {
      // Insert in the correct position
      insertBlockAtIndex(container, newSection, block.index);
    }
  }
}

function blockToSection(block: RenderedBlock): string {
  return `<section data-block-index="${block.index}" data-line-start="${block.line_start}" data-line-end="${block.line_end}">${block.html}</section>`;
}

function insertBlockAtIndex(
  container: HTMLElement,
  newSection: HTMLElement,
  index: number
) {
  const all = Array.from(
    container.querySelectorAll<HTMLElement>("[data-block-index]")
  );

  // Find the first existing block with a higher index
  const after = all.find(
    (el) => parseInt(el.dataset.blockIndex ?? "0", 10) > index
  );

  if (after) {
    container.insertBefore(newSection, after);
  } else {
    container.appendChild(newSection);
  }
}
