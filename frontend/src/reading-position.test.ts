import { afterEach, describe, expect, test, vi } from "vitest";

import {
  MARGIN_GAP,
  chooseHeading,
  headingAt,
  hitsByHeading,
  marginColumn,
  refreshReadingPosition,
} from "./reading-position";

describe("marginColumn", () => {
  test("moves the column up against the page, a gap short of the text", () => {
    // A wide window: the page is centred far from the edge the column is laid
    // out at, so the column travels most of that distance to reach it.
    expect(marginColumn(500)).toEqual({ offset: 500 - MARGIN_GAP, crowded: false });
  });

  test("stays where it is laid out when the page is exactly a gap away", () => {
    expect(marginColumn(MARGIN_GAP)).toEqual({ offset: 0, crowded: false });
  });

  test("rounds to whole pixels", () => {
    expect(marginColumn(300.6).offset).toEqual(Math.round(300.6 - MARGIN_GAP));
  });

  test("gives way when the margin cannot hold it at that distance", () => {
    // Magnifying the page widens the column while the margin's occupant keeps
    // its size, so the margin closes from the document's side.
    expect(marginColumn(MARGIN_GAP - 1)).toEqual({ offset: 0, crowded: true });
  });

  test("gives way rather than being written over the text", () => {
    expect(marginColumn(-118)).toEqual({ offset: 0, crowded: true });
  });
});

describe("filtered Contents marks", () => {
  test("groups hidden headings under the last visible heading without duplicate colours", () => {
    const body = document.createElement("div");
    body.innerHTML = `
      <h4 id="before">Before</h4><span class="user-highlight" data-color="pink">x</span>
      <h1 id="chapter">Chapter</h1>
      <h2 id="section">Section</h2><span class="user-highlight" data-color="orange">x</span>
      <h3 id="hidden">Hidden</h3><span class="pinned-highlight" data-color="blue">x</span>
      <h4 id="deeper">Deeper</h4><span class="user-highlight" data-color="orange">x</span>
      <h1 id="next">Next</h1><span class="search-highlight">x</span>`;
    expect(hitsByHeading(body, new Set(["chapter", "section", "next"]))).toEqual(
      new Map([
        ["section", ["var(--mark-orange)", "var(--mark-blue)"]],
        ["next", ["var(--data-lemon-color-emphasis)"]],
      ]),
    );
    expect(hitsByHeading(body).get("hidden")).toEqual(["var(--mark-blue)"]);
    expect(hitsByHeading(body).get("before")).toEqual(["var(--mark-pink)"]);
    expect(hitsByHeading(body, new Set())).toEqual(new Map());
  });
});

describe("headingAt", () => {
  // Four headings; the document stops scrolling at 1000, so only the first two
  // can be brought to the top of the view.
  const offsets = [0, 600, 1200, 1500];

  test("is the last heading to have passed the top", () => {
    expect(headingAt(offsets, 0, 1000)).toBe(0);
    expect(headingAt(offsets, 599, 5000)).toBe(1);
    expect(headingAt(offsets, 590, 5000)).toBe(0);
    expect(headingAt(offsets, 1300, 5000)).toBe(2);
  });

  test("is the first heading above it, and none without headings", () => {
    expect(headingAt([300, 600], 0, 5000)).toBe(0);
    expect(headingAt([], 0, 5000)).toBe(-1);
  });

  test("reaches the last heading at the end of the document", () => {
    expect(headingAt(offsets, 1000, 1000)).toBe(3);
  });

  test("passes through every heading of the last screen in order", () => {
    const seen = new Set<number>();
    let before = 0;
    for (let top = 0; top <= 1000; top += 10) {
      const at = headingAt(offsets, top, 1000);
      expect(at).toBeGreaterThanOrEqual(before);
      before = at;
      seen.add(at);
    }
    expect([...seen]).toEqual([0, 1, 2, 3]);
  });

  test("a heading that reaches the top is the one read there", () => {
    expect(headingAt(offsets, 600, 1000)).toBe(1);
  });

  test("a document that does not scroll stays at its first heading", () => {
    expect(headingAt([0, 100, 200], 0, 0)).toBe(0);
  });
});

describe("the section marked as being read", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    document.body.innerHTML = "";
  });

  const offsets = { one: 0, two: 600, three: 1200, four: 1500 };

  /** A document that stops scrolling at 1000, with its contents beside it. */
  function page(scrollTop: number): HTMLElement {
    vi.stubGlobal("requestAnimationFrame", (run: () => void) => run());
    const ids = Object.keys(offsets);
    document.body.innerHTML = `<div class="content-area"><div class="content"><article
      class="markdown-body">${ids.map((id) => `<h2 id="${id}">${id}</h2>`).join("")}</article></div>
      <nav>${ids.map((id) => `<button class="contents-toc-row" data-heading="${id}"></button>`).join("")}</nav></div>`;
    const content = document.querySelector<HTMLElement>(".content")!;
    Object.defineProperty(content, "clientHeight", { value: 800 });
    Object.defineProperty(content, "scrollHeight", { value: 1800 });
    for (const [id, offset] of Object.entries(offsets)) {
      const heading = document.getElementById(id)!;
      heading.getBoundingClientRect = () => new DOMRect(0, offset - content.scrollTop, 100, 30);
    }
    content.scrollTop = scrollTop;
    return content;
  }

  const current = (): string | undefined =>
    document.querySelector<HTMLElement>("[data-current]")?.dataset.heading;

  test("is the last one at the end", () => {
    page(1000);
    refreshReadingPosition();
    expect(current()).toBe("four");
  });

  test("is the one asked for when the end is as far as it goes", () => {
    page(1000);
    chooseHeading("three");
    expect(current()).toBe("three");
  });

  test("is the reader's again once they leave", () => {
    const content = page(1000);
    chooseHeading("three");
    content.scrollTop = 600;
    refreshReadingPosition();
    expect(current()).toBe("two");
    content.scrollTop = 1000;
    refreshReadingPosition();
    expect(current()).toBe("four");
  });
});

describe("a page nobody touches", () => {
  test("is left as it is by the second look at it", async () => {
    document.body.innerHTML = `
      <div class="content"><div class="content-area">
        <div class="markdown-body">
          <h1 id="one">One</h1><span class="user-highlight" data-color="pink">x</span>
        </div>
      </div></div>
      <button class="contents-gutter-tick" data-heading="one"></button>
      <button class="contents-toc-row" data-heading="one"></button>`;
    refreshReadingPosition();
    await new Promise((resolve) => setTimeout(resolve, 50));

    // Any change at all would have the renderer look again, and ask for this
    // again when it is done, for as long as the document is open.
    const changes: MutationRecord[] = [];
    const observer = new MutationObserver((records) => changes.push(...records));
    observer.observe(document.body, { attributes: true, childList: true, subtree: true });
    refreshReadingPosition();
    await new Promise((resolve) => setTimeout(resolve, 50));
    observer.disconnect();

    expect(document.querySelector("[data-current]")).not.toBeNull();
    expect(document.querySelector("[data-hit]")).not.toBeNull();
    expect(changes).toEqual([]);
  });
});
