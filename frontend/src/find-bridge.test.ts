import { readFileSync } from "node:fs";
import { URL as NodeURL } from "node:url";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import * as search from "./find-in-page";

vi.mock("./scroll-controller", () => ({ toElement: vi.fn() }));

// Run the exact scripts that HeaderFind and the Rust dispatcher send to the
// WebView. This covers bridge ordering and teardown without a native window.
const component = readFileSync(
  new NodeURL("../../crates/quietmark/src/components/find.rs", import.meta.url),
  "utf8",
);
const dispatcher = readFileSync(
  new NodeURL("../../crates/quietmark/src/keybindings/dispatcher/search.rs", import.meta.url),
  "utf8",
);
function run(name: string): void {
  const source = component.match(new RegExp(`const ${name}: &str = r#"([\\s\\S]*?)"#;`));
  if (!source) throw new Error(`Missing production script ${name}`);
  new Function(source[1])();
}
function navigate(direction: "next" | "prev"): void {
  const source = dispatcher.match(/r#"(\(\(\) => \{\{[\s\S]*?)"#/);
  if (!source) throw new Error("Missing production navigation script");
  new Function(
    source[1].replace(/\{\{/g, "{").replace(/\}\}/g, "}").replace("{direction}", direction),
  )();
}
let report: Parameters<Parameters<typeof search.setup>[0]>[0];
const input = () => document.querySelector<HTMLInputElement>(".search-input")!;

beforeEach(() => {
  document.body.innerHTML =
    '<input class="search-input"><article class="markdown-body"><p>alpha alpha beta</p></article>';
  window.QuietMark = { search } as typeof window.QuietMark;
  search.setup((data) => {
    report = data;
  });
});
afterEach(() => {
  search.clear();
  search.setPinned([]);
  document.body.innerHTML = "";
});

test("the navigation bridge reads the live query, starts at one, and keeps focus and text", () => {
  input().value = "alpha";
  // Enter can arrive before the input's JS_FIND evaluation.
  navigate("next");
  expect(report).toMatchObject({ query: "alpha", count: 2, current: 1 });
  navigate("next");
  expect(report.current).toBe(2);
  run("JS_FIND"); // A queued duplicate input event must not rewind navigation.
  navigate("prev");
  expect(report.current).toBe(1);
  expect(input().value).toBe("alpha");
  expect(document.activeElement).toBe(input());
});

test("Clear empties only Find and restores overlapping pinned matches", () => {
  search.setPinned([
    { id: "p", pattern: "alpha", color: "green", caseSensitive: false, disabled: false },
  ]);
  input().value = "alpha";
  run("JS_FIND");
  run("JS_CLEAR");
  expect(input().value).toBe("");
  expect(report).toMatchObject({ query: "", count: 0, current: 0 });
  expect(document.querySelectorAll(".pinned-highlight")).toHaveLength(2);
  expect(document.activeElement).toBe(input());
});

test("late teardown cannot clear a newly opened Find, and actual close removes temporary marks", () => {
  input().value = "alpha";
  run("JS_FIND");
  input().outerHTML = '<input class="search-input" value="beta">';
  run("JS_FOCUS");
  navigate("next");
  run("JS_CLOSE");
  expect(input().value).toBe("beta");
  expect(report).toMatchObject({ query: "beta", count: 1, current: 1 });
  input().remove();
  run("JS_CLOSE");
  expect(report).toMatchObject({ query: "", count: 0, current: 0 });
  expect(document.querySelectorAll(".search-highlight")).toHaveLength(0);
});

test("a newly opened empty field clears stale results, but refocusing an open search keeps navigation", () => {
  input().value = "alpha";
  run("JS_FOCUS");
  navigate("next");
  navigate("next");
  run("JS_FOCUS");
  expect(report.current).toBe(2);
  input().outerHTML = '<input class="search-input">';
  run("JS_FOCUS");
  expect(report).toMatchObject({ query: "", count: 0, current: 0 });
});
