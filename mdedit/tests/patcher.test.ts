import { describe, it, expect, beforeEach } from "vitest";
import { JSDOM } from "jsdom";

// We need a DOM environment for the patcher
const dom = new JSDOM("<!DOCTYPE html><html><body></body></html>");
global.document = dom.window.document as unknown as Document;

// Import after setting up DOM
const { patchPreview } = await import("../src/lib/preview/patcher");

describe("patchPreview", () => {
  let container: HTMLElement;

  beforeEach(() => {
    container = document.createElement("div");
  });

  it("does a full render with all blocks", () => {
    const blocks = [
      { index: 0, line_start: 0, line_end: 2, html: "<h1>Hello</h1>" },
      { index: 1, line_start: 3, line_end: 5, html: "<p>World</p>" },
    ];
    patchPreview(container, blocks, true);

    const sections = container.querySelectorAll("[data-block-index]");
    expect(sections.length).toBe(2);
    expect(sections[0].innerHTML).toBe("<h1>Hello</h1>");
    expect(sections[1].innerHTML).toBe("<p>World</p>");
  });

  it("updates only changed blocks on incremental render", () => {
    // Initial full render
    patchPreview(
      container,
      [
        { index: 0, line_start: 0, line_end: 2, html: "<h1>Hello</h1>" },
        { index: 1, line_start: 3, line_end: 5, html: "<p>Original</p>" },
      ],
      true
    );

    // Incremental update of block 1 only
    patchPreview(
      container,
      [{ index: 1, line_start: 3, line_end: 5, html: "<p>Updated</p>" }],
      false
    );

    const sections = container.querySelectorAll("[data-block-index]");
    expect(sections.length).toBe(2);
    expect(sections[0].innerHTML).toBe("<h1>Hello</h1>"); // unchanged
    expect(sections[1].innerHTML).toBe("<p>Updated</p>"); // updated
  });

  it("adds new blocks on incremental if block is missing", () => {
    patchPreview(
      container,
      [{ index: 0, line_start: 0, line_end: 2, html: "<h1>Hello</h1>" }],
      true
    );

    patchPreview(
      container,
      [{ index: 1, line_start: 3, line_end: 5, html: "<p>New block</p>" }],
      false
    );

    const sections = container.querySelectorAll("[data-block-index]");
    expect(sections.length).toBe(2);
  });

  it("preserves data attributes for scroll sync", () => {
    patchPreview(
      container,
      [{ index: 0, line_start: 5, line_end: 10, html: "<p>text</p>" }],
      true
    );

    const section = container.querySelector<HTMLElement>("[data-block-index='0']")!;
    expect(section.dataset.lineStart).toBe("5");
    expect(section.dataset.lineEnd).toBe("10");
  });
});
