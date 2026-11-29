import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { clear, find, navigate, navigateTo, reapply, setPinned, setup } from "./find-in-page";
import { toElement } from "./scroll-controller";

vi.mock("./scroll-controller", () => ({ toElement: vi.fn() }));

let reports: Parameters<Parameters<typeof setup>[0]>[0][] = [];
const latest = () => reports[reports.length - 1];
const root = () => document.querySelector<HTMLElement>(".markdown-body")!;
const active = () => root().querySelector(".search-highlight-active");
const pins = [
  { id: "p1", pattern: "alpha", color: "blue" as const, caseSensitive: false, disabled: false },
];

beforeEach(() => {
  document.body.innerHTML = `<input class="search-input" value="alpha">
    <article class="markdown-body"><p>alpha beta alpha ALPHA</p></article>`;
  reports = [];
  setup((report) => reports.push(report));
  vi.clearAllMocks();
});

afterEach(() => {
  clear();
  setPinned([]);
  document.body.innerHTML = "";
});

test("typing previews all matches without scrolling or taking the input focus", () => {
  const input = document.querySelector<HTMLInputElement>("input")!;
  input.focus();
  find(input.value);
  expect(latest()).toMatchObject({ query: "alpha", count: 3, current: 0 });
  expect(root().querySelectorAll(".search-highlight")).toHaveLength(3);
  expect(active()).toBeNull();
  expect(toElement).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(input);
});

test("first Enter visits the first hit; repeated navigation preserves text and wraps", () => {
  const input = document.querySelector<HTMLInputElement>("input")!;
  input.focus();
  find(input.value);
  for (const current of [1, 2, 3, 1]) {
    navigate("next", input.value);
    expect(latest()).toMatchObject({ query: "alpha", count: 3, current });
    expect(active()).toBe(root().querySelectorAll(".search-highlight")[current - 1]);
    expect(input.value).toBe("alpha");
    expect(document.activeElement).toBe(input);
  }
  expect(toElement).toHaveBeenCalledTimes(4);
  navigate("prev");
  expect(latest().current).toBe(3);
});

test("first Previous visits the last hit, and a one-hit search wraps to itself", () => {
  find("alpha");
  navigate("prev");
  expect(latest().current).toBe(3);
  find("beta");
  navigate("next");
  navigate("prev");
  navigate("next");
  expect(latest()).toMatchObject({ count: 1, current: 1, query: "beta" });
});

test("an edited query and an Enter ahead of the input bridge both start at hit one", () => {
  find("alpha");
  navigate("next");
  navigate("next");
  navigate("next", "beta");
  expect(latest()).toMatchObject({ count: 1, current: 1, query: "beta" });
  expect(active()?.textContent).toBe("beta");
  find("alpha");
  expect(latest().current).toBe(0);
  navigate("next");
  expect(latest().current).toBe(1);
});

test("a delayed duplicate input event does not reset navigation", () => {
  find("alpha");
  navigate("next");
  navigate("next");
  find("alpha");
  expect(latest().current).toBe(2);
  navigate("next");
  expect(latest().current).toBe(3);
});

test("no results never falls back to unrelated pinned matches", () => {
  setPinned(pins);
  find("missing");
  navigate("next");
  navigate("prev");
  expect(latest()).toMatchObject({ count: 0, current: 0, query: "missing", matches: [] });
  expect(toElement).not.toHaveBeenCalled();
  expect(active()).toBeNull();
  expect(root().querySelectorAll(".pinned-highlight")).toHaveLength(3);
});

test("clearing restores overlapping pinned marks and cannot delete them through navigation", () => {
  const text = root().textContent;
  setPinned(pins);
  find("alpha");
  navigate("next");
  clear();
  expect(latest()).toMatchObject({ count: 0, current: 0, query: "", matches: [] });
  expect(root().querySelectorAll(".search-highlight")).toHaveLength(0);
  expect(root().querySelectorAll(".pinned-highlight")).toHaveLength(3);
  navigate("next");
  clear();
  expect(root().textContent).toBe(text);
  expect(root().querySelectorAll(".pinned-highlight")).toHaveLength(3);
});

test("pin updates preserve the selected result and do not scroll", () => {
  find("alpha");
  navigate("next");
  navigate("next");
  vi.mocked(toElement).mockClear();
  setPinned(pins);
  expect(latest()).toMatchObject({ query: "alpha", current: 2, count: 3 });
  expect(active()).toBe(root().querySelectorAll(".search-highlight")[1]);
  expect(toElement).not.toHaveBeenCalled();
});

test("reload reapplication preserves the index, clamps removed hits, and never scrolls", () => {
  find("alpha");
  navigateTo(2);
  root().innerHTML = "<p>alpha alpha</p>";
  vi.mocked(toElement).mockClear();
  reapply();
  expect(latest()).toMatchObject({ current: 2, count: 2 });
  expect(active()).toBe(root().querySelectorAll(".search-highlight")[1]);
  expect(toElement).not.toHaveBeenCalled();
});

test("document replacement discards detached matches, even with the same query", () => {
  find("alpha");
  navigate("next");
  root().outerHTML = '<article class="markdown-body"><p>alpha new</p></article>';
  find("alpha");
  expect(latest()).toMatchObject({ count: 1, current: 0 });
  navigate("next");
  expect(active()?.isConnected).toBe(true);
  root().remove();
  reapply();
  navigate("next");
  expect(latest()).toMatchObject({ query: "alpha", count: 0, current: 0 });
});

test("overlapping occurrences never duplicate or change document text", () => {
  root().textContent = "banana aaaa";
  find("ana");
  expect(latest().count).toBe(1);
  expect(root().textContent).toBe("banana aaaa");
  find("aa");
  expect(latest().count).toBe(2);
  clear();
  expect(root().textContent).toBe("banana aaaa");
});

test("literal punctuation, Arabic, inline code and tables remain searchable", () => {
  root().innerHTML =
    "<p>مرحبا مرحبا [a+b] <code>[a+b]</code></p><table><tr><td>[a+b]</td></tr></table>";
  find("مرحبا");
  navigate("next");
  expect(latest()).toMatchObject({ count: 2, current: 1 });
  find("[a+b]");
  expect(latest().count).toBe(3);
});

test("the link a playing video holds is not a match", () => {
  const url = "https://github.com/user-attachments/assets/2f1c9e0a";
  document.body.innerHTML = `
    <article class="markdown-body">
      <p>Uploaded to github.</p>
      <p><video src="${url}" controls><a href="${url}">${url}</a></video></p>
    </article>`;
  let count: number | undefined;
  setup((found) => {
    count = found.count;
  });

  find("github");

  expect(count).toBe(1);
});
