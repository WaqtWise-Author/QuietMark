import { afterEach, beforeAll, describe, expect, test } from "vitest";

import { setupRowHover } from "./row-hover";

describe("the note with a row's whole name", () => {
  beforeAll(setupRowHover);
  afterEach(() => {
    document.querySelector(".left-sidebar-tree-node-content")?.remove();
  });

  function row(): { label: HTMLElement; button: HTMLElement } {
    document.body.insertAdjacentHTML(
      "beforeend",
      `<div class="left-sidebar-tree-node-content"><span class="left-sidebar-tree-label">A long
      name</span><div class="left-sidebar-row-actions"><button>Copy</button></div></div>`,
    );
    const label = document.querySelector<HTMLElement>(".left-sidebar-tree-label")!;
    Object.defineProperty(label, "scrollWidth", { value: 300 });
    Object.defineProperty(label, "clientWidth", { value: 100 });
    return { label, button: document.querySelector<HTMLElement>("button")! };
  }

  const over = (el: HTMLElement): boolean =>
    el.dispatchEvent(new Event("mouseover", { bubbles: true }));
  const shown = (): boolean => !document.querySelector<HTMLElement>(".row-hover")!.hidden;

  test("gives way to the note of a control on the same row", () => {
    const { label, button } = row();
    over(label);
    expect(shown()).toBe(true);
    over(button);
    expect(shown()).toBe(false);
    over(label);
    expect(shown()).toBe(true);
  });
});
