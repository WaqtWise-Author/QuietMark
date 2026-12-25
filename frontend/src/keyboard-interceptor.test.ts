import { describe, test, expect } from "vitest";
import { inputMethodHasKey, isEditingShortcut } from "./keyboard-interceptor";

describe("isEditingShortcut", () => {
  const ctrl = (key: string, held: { metaKey?: boolean; altKey?: boolean } = {}) =>
    isEditingShortcut({ key, ctrlKey: true, metaKey: false, altKey: false, ...held });

  test.each(["c", "v", "x", "a", "C"])("Ctrl+%s is left to the browser", (key) => {
    expect(ctrl(key)).toBe(true);
  });

  test("another letter, or another modifier, is not an editing shortcut", () => {
    expect(ctrl("f")).toBe(false);
    expect(ctrl("c", { metaKey: true })).toBe(false);
    expect(ctrl("v", { altKey: true })).toBe(false);
    expect(isEditingShortcut({ key: "c", ctrlKey: false, metaKey: false, altKey: false })).toBe(
      false,
    );
  });
});

// ============================================================================
// inputMethodHasKey
// ============================================================================

/** A keystroke with nothing unusual about it. */
function keystroke(overrides: Partial<Parameters<typeof inputMethodHasKey>[0]> = {}) {
  return {
    composing: false,
    isComposing: false,
    keyCode: 74,
    editable: false,
    ...overrides,
  };
}

describe("inputMethodHasKey", () => {
  test("an ordinary keystroke is the shortcuts'", () => {
    expect(inputMethodHasKey(keystroke())).toBe(false);
  });

  test("a composition in progress is the input method's", () => {
    expect(inputMethodHasKey(keystroke({ isComposing: true }))).toBe(true);
    expect(inputMethodHasKey(keystroke({ composing: true }))).toBe(true);
  });

  test("the keystroke that begins a composition, inside a field, is the input method's", () => {
    // `compositionstart` has not arrived yet; 229 is what says so.
    expect(inputMethodHasKey(keystroke({ keyCode: 229, editable: true }))).toBe(true);
  });

  test("229 over the document is still the shortcuts'", () => {
    // Some input methods report it for every key while they are selected, and
    // there is nothing to compose into here. Reading it would take every
    // keystroke in the window away from the shortcuts.
    expect(inputMethodHasKey(keystroke({ keyCode: 229 }))).toBe(false);
  });
});
