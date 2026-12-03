import { describe, it, expect } from "vitest";
import { EditorSelection, EditorState } from "@codemirror/state";
import {
  dispatchMarkdownFormat,
  detectActiveFormats,
  type EditorTarget,
} from "../src/lib/editor/format";

function createHarness(doc: string, from: number, to = from) {
  let state = EditorState.create({
    doc,
    selection: EditorSelection.range(from, to),
  });
  const target: EditorTarget = {
    get state() {
      return state;
    },
    dispatch(tr) {
      state = tr.state;
    },
  };
  return {
    target,
    text: () => state.doc.toString(),
    sel: () => {
      const m = state.selection.main;
      return [m.from, m.to] as const;
    },
    formats: () => detectActiveFormats(state),
  };
}

describe("dispatchMarkdownFormat inline toggles", () => {
  it.each([
    ["bold", "**hello**"],
    ["italic", "_hello_"],
    ["strikethrough", "~~hello~~"],
    ["highlight", "==hello=="],
    ["code", "`hello`"],
    ["sup", "^hello^"],
    ["sub", "~hello~"],
  ])("toggles %s on and back off cleanly with selection", (type, wrapped) => {
    const h = createHarness("hello world", 0, 5);
    expect(dispatchMarkdownFormat(h.target, type)).toBe(true);
    expect(h.text()).toBe(`${wrapped} world`);

    // Second toggle sees surrounding markers and unwraps
    expect(dispatchMarkdownFormat(h.target, type)).toBe(true);
    expect(h.text()).toBe("hello world");
    expect(h.sel()).toEqual([0, 5]);
  });

  it("unwraps when selection itself includes markers", () => {
    const h = createHarness("**bold** rest", 0, 8);
    dispatchMarkdownFormat(h.target, "bold");
    expect(h.text()).toBe("bold rest");
    expect(h.sel()).toEqual([0, 4]);
  });

  it("supports both _..._ and *...* for italic", () => {
    const hStar = createHarness("*italics* here", 1, 8);
    expect(hStar.formats().italic).toBe(true);
    dispatchMarkdownFormat(hStar.target, "italic");
    expect(hStar.text()).toBe("italics here");

    const hStarIncl = createHarness("*italics* here", 0, 9);
    dispatchMarkdownFormat(hStarIncl.target, "italic");
    expect(hStarIncl.text()).toBe("italics here");
  });

  it("unwraps when cursor sits inside formatted span with empty selection", () => {
    const h = createHarness("say **hello** now", 7); // cursor inside hello
    expect(h.formats().bold).toBe(true);
    dispatchMarkdownFormat(h.target, "bold");
    expect(h.text()).toBe("say hello now");
    expect(h.formats().bold).toBe(false);
  });

  it("does not misidentify **bold** as *italic* or ~~strike~~ as ~sub~", () => {
    const hBold = createHarness("**word**", 2, 6);
    expect(hBold.formats().bold).toBe(true);
    expect(hBold.formats().italic).toBe(false);
    dispatchMarkdownFormat(hBold.target, "italic");
    expect(hBold.text()).toBe("**_word_**");

    const hStrike = createHarness("~~word~~", 2, 6);
    expect(hStrike.formats().strikethrough).toBe(true);
    expect(hStrike.formats().sub).toBe(false);
  });

  it("inserts placeholder cleanly on empty cursor and removes on second click", () => {
    const h = createHarness("", 0);
    dispatchMarkdownFormat(h.target, "bold");
    expect(h.text()).toBe("**bold text**");
    expect(h.sel()).toEqual([2, 11]);
    dispatchMarkdownFormat(h.target, "bold");
    expect(h.text()).toBe("bold text");
  });
});

describe("dispatchMarkdownFormat line-prefix toggles", () => {
  it.each([
    ["h1", "# Heading"],
    ["h2", "## Heading"],
    ["h3", "### Heading"],
    ["ul", "- Heading"],
    ["ol", "1. Heading"],
    ["task", "- [ ] Heading"],
    ["quote", "> Heading"],
  ])("toggles %s on and back off cleanly", (type, expected) => {
    const h = createHarness("Heading", 2);
    dispatchMarkdownFormat(h.target, type);
    expect(h.text()).toBe(expected);

    dispatchMarkdownFormat(h.target, type);
    expect(h.text()).toBe("Heading");
  });

  it("replaces heading levels cleanly instead of stacking prefixes", () => {
    const h = createHarness("# Title", 3);
    expect(h.formats().heading).toBe(1);
    dispatchMarkdownFormat(h.target, "h2");
    expect(h.text()).toBe("## Title");
    expect(h.formats().heading).toBe(2);

    dispatchMarkdownFormat(h.target, "h2");
    expect(h.text()).toBe("Title");
    expect(h.formats().heading).toBe(0);
  });

  it("preserves indentation and strips checked tasks when toggling task", () => {
    const h = createHarness("  - [x] Done item", 4);
    expect(h.formats().listType).toBe("task");
    dispatchMarkdownFormat(h.target, "task");
    expect(h.text()).toBe("  Done item");

    dispatchMarkdownFormat(h.target, "ul");
    expect(h.text()).toBe("  - Done item");
    dispatchMarkdownFormat(h.target, "task");
    expect(h.text()).toBe("  - [ ] Done item");
  });

  it("toggles all lines in a multi-line selection", () => {
    const h = createHarness("alpha\nbeta\ngamma", 0, 16);
    dispatchMarkdownFormat(h.target, "ul");
    expect(h.text()).toBe("- alpha\n- beta\n- gamma");
    dispatchMarkdownFormat(h.target, "ul");
    expect(h.text()).toBe("alpha\nbeta\ngamma");
  });
});
