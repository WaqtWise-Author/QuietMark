import { afterEach, describe, expect, it, vi } from "vitest";
import { latinKey, setupLayoutKeys, type LayoutKey } from "./layout-key";

const pressed = (key: string, keyCode: number, over: Partial<LayoutKey> = {}) =>
  latinKey({
    key,
    keyCode,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    altGraph: false,
    editable: false,
    ...over,
  });

describe("latinKey", () => {
  it("names an Arabic key by the letter it stands on", () => {
    expect(pressed("ب", 70, { ctrlKey: true })).toBe("f");
    expect(pressed("ب", 70)).toBe("f");
    // One key that types two letters.
    expect(pressed("لا", 66, { ctrlKey: true })).toBe("b");
  });

  it("answers Shift on an Arabic layout, brackets and all", () => {
    expect(pressed("لإ", 84, { ctrlKey: true, shiftKey: true })).toBe("T");
    expect(pressed("]", 70, { ctrlKey: true, shiftKey: true })).toBe("F");
    expect(pressed("]", 70, { shiftKey: true })).toBeNull();
  });

  it("names the keys beside the letters", () => {
    expect(pressed("و", 188, { ctrlKey: true })).toBe(",");
    expect(pressed("ظ", 191)).toBe("/");
    expect(pressed("؟", 191, { shiftKey: true })).toBe("?");
    expect(pressed("١", 49, { ctrlKey: true })).toBe("1");
  });

  it("leaves a Latin layout as it is", () => {
    expect(pressed("f", 70, { ctrlKey: true })).toBeNull();
    expect(pressed("é", 50, { ctrlKey: true })).toBeNull();
    expect(pressed("ö", 192, { ctrlKey: true })).toBeNull();
    expect(pressed(",", 188, { ctrlKey: true })).toBeNull();
    expect(pressed("Enter", 13, { ctrlKey: true })).toBeNull();
    expect(pressed("@", 81, { ctrlKey: true, altKey: true })).toBeNull();
    expect(pressed("@", 81, { ctrlKey: true, altGraph: true })).toBeNull();
  });

  it("leaves what is being written alone", () => {
    expect(pressed("ب", 70, { editable: true })).toBeNull();
    expect(pressed("ب", 70, { editable: true, ctrlKey: true })).toBe("f");
  });
});

describe("setupLayoutKeys", () => {
  afterEach(() => document.body.replaceChildren());

  it("renames the key before any other listener reads it", () => {
    setupLayoutKeys();
    const seen = vi.fn();
    document.addEventListener("keydown", (event) => seen(event.key), { capture: true });
    const field = document.body.appendChild(document.createElement("input"));
    const press = (target: EventTarget, init: KeyboardEventInit) =>
      target.dispatchEvent(new KeyboardEvent("keydown", { bubbles: true, ...init }));

    press(document.body, { key: "ب", keyCode: 70, ctrlKey: true });
    press(field, { key: "ب", keyCode: 70 });
    field.readOnly = true;
    press(field, { key: "ب", keyCode: 70 });

    expect(seen.mock.calls.flat()).toEqual(["f", "ب", "f"]);
  });
});
