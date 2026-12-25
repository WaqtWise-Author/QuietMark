import { afterEach, beforeEach, expect, test, vi } from "vitest";

import { currentTheme } from "./theme";
import { printDocument, setCurrentTheme } from "./theme-switch";

let printedIn: string[];

beforeEach(() => {
  printedIn = [];
  document.body.innerHTML = "<div data-page></div>";
  vi.stubGlobal("print", () => printedIn.push(currentTheme()));
});
afterEach(() => {
  putDialogAway();
  vi.unstubAllGlobals();
});

function putDialogAway(): void {
  window.dispatchEvent(new Event("afterprint"));
}

test.each([
  ["dark_beam", "light_beam"],
  ["dark_high_contrast", "light_high_contrast"],
  ["light_balanced_contrast", "light_balanced_contrast"],
])("%s is printed as %s, and is back when the dialog is put away", async (theme, paper) => {
  setCurrentTheme(theme);
  await printDocument();
  // The dialog draws the page again for as long as it is open.
  expect(currentTheme()).toBe(paper);
  putDialogAway();

  expect(printedIn).toEqual([paper]);
  expect(currentTheme()).toBe(theme);
});

test("a theme chosen meanwhile is the one that stays", async () => {
  setCurrentTheme("dark");
  await printDocument();
  setCurrentTheme("dark_beam");
  putDialogAway();

  expect(currentTheme()).toBe("dark_beam");
});

test("asked twice, it opens one dialog, and can be asked again after it", async () => {
  setCurrentTheme("dark_beam");
  await Promise.all([printDocument(), printDocument()]);
  expect(printedIn).toEqual(["light_beam"]);
  putDialogAway();

  await printDocument();
  expect(printedIn).toEqual(["light_beam", "light_beam"]);
});
