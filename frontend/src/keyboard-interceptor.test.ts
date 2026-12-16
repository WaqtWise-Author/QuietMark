import { describe, test, expect } from "vitest";
import {
  inputMethodHasKey,
  isTaskSwitcherShortcut,
  shouldSwallowReservedKey,
} from "./keyboard-interceptor";

// ============================================================================
// shouldSwallowReservedKey
// ============================================================================

const NONE: ReadonlySet<string> = new Set();

/** Build a decision input with sensible defaults for the fields under test. */
function decision(overrides: {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  boundPrimaryKeys?: ReadonlySet<string>;
}) {
  return {
    key: overrides.key,
    ctrlKey: overrides.ctrlKey ?? false,
    metaKey: overrides.metaKey ?? false,
    altKey: overrides.altKey ?? false,
    boundPrimaryKeys: overrides.boundPrimaryKeys ?? NONE,
  };
}

describe("shouldSwallowReservedKey", () => {
  test("Windows Ctrl+C is reserved when unbound", () => {
    expect(shouldSwallowReservedKey(decision({ key: "c", ctrlKey: true }))).toBe(true);
  });

  test("Windows Ctrl+X is NOT swallowed when bound by config", () => {
    // Emacs binds the Ctrl+x prefix; the config override must let it through.
    expect(
      shouldSwallowReservedKey(
        decision({
          key: "x",
          ctrlKey: true,
          boundPrimaryKeys: new Set(["x", "v", "c"]),
        }),
      ),
    ).toBe(false);
  });

  test("Windows Ctrl+V (bound, later chord) is NOT swallowed", () => {
    expect(
      shouldSwallowReservedKey(
        decision({
          key: "v",
          ctrlKey: true,
          boundPrimaryKeys: new Set(["v"]),
        }),
      ),
    ).toBe(false);
  });

  test("Windows uppercase key is matched case-insensitively", () => {
    expect(shouldSwallowReservedKey(decision({ key: "C", ctrlKey: true }))).toBe(true);
  });

  test("Super/Windows key alone is never swallowed", () => {
    // The Windows key reads as metaKey on Windows (the secondary modifier).
    expect(shouldSwallowReservedKey(decision({ key: "c", metaKey: true }))).toBe(false);
  });

  test("Windows Ctrl+Meta (secondary also held) is not swallowed", () => {
    expect(shouldSwallowReservedKey(decision({ key: "c", ctrlKey: true, metaKey: true }))).toBe(
      false,
    );
  });

  test("primary+Alt is not swallowed (Alt escapes the reserved gate)", () => {
    expect(shouldSwallowReservedKey(decision({ key: "v", ctrlKey: true, altKey: true }))).toBe(
      false,
    );
  });

  test("non-reserved primary+letter is not swallowed", () => {
    expect(shouldSwallowReservedKey(decision({ key: "n", ctrlKey: true }))).toBe(false);
  });

  test("reserved letter without the primary modifier is not swallowed", () => {
    expect(shouldSwallowReservedKey(decision({ key: "c" }))).toBe(false);
  });
});

// ============================================================================
// isTaskSwitcherShortcut
// ============================================================================

describe("isTaskSwitcherShortcut", () => {
  test("Alt+Tab is left to the operating system", () => {
    expect(isTaskSwitcherShortcut("Tab", true)).toBe(true);
  });

  test("ordinary Tab and other Alt shortcuts are not treated as task switching", () => {
    expect(isTaskSwitcherShortcut("Tab", false)).toBe(false);
    expect(isTaskSwitcherShortcut("ArrowDown", true)).toBe(false);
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
  test("an ordinary keystroke is the keybindings'", () => {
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

  test("229 over the document is still the keybindings'", () => {
    // Some input methods report it for every key while they are selected, and
    // there is nothing to compose into here. Reading it would take every
    // keystroke in the window away from the bindings.
    expect(inputMethodHasKey(keystroke({ keyCode: 229 }))).toBe(false);
  });
});
