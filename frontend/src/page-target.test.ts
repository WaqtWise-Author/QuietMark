import { expect, test } from "vitest";

import { pageTarget } from "./page-target";

test("a heading is found by its id even when the app has an element of that name", () => {
  document.body.innerHTML =
    '<div id="main"><div class="markdown-body"><h2 id="main">Main</h2><h2 id="1-ملخص">x</h2></div></div>';

  expect(pageTarget("main")?.tagName).toBe("H2");
  expect(pageTarget("1-ملخص")?.tagName).toBe("H2");
  expect(pageTarget("gone")).toBeNull();
  expect(pageTarget("")).toBeNull();
});
