import { afterEach, describe, expect, test } from "vitest";

import { clearCursor, setFromContextTarget } from "./content-cursor";

describe("the block a right click landed on", () => {
  afterEach(() => {
    clearCursor();
    document.body.innerHTML = "";
  });

  const page = (): HTMLElement => {
    document.body.innerHTML =
      '<article class="markdown-body"><p>one</p><ul><li><p>two</p></li></ul><hr></article>';
    return document.body;
  };
  const marked = () => Array.from(document.querySelectorAll(".content-cursor-active"));

  test("is the outermost one, and only the last one is marked", () => {
    const [first, nested] = page().querySelectorAll("p");
    setFromContextTarget(first);
    expect(marked()).toEqual([first]);

    setFromContextTarget(nested);
    expect(marked()).toEqual([document.querySelector("ul")]);
  });

  test("is let go with its mark", () => {
    setFromContextTarget(page().querySelector("p")!);
    clearCursor();
    expect(marked()).toEqual([]);
  });
});
