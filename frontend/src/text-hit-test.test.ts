import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { isTextAtPoint } from "./text-hit-test";
describe("actual text rectangles", () => {
  let content: HTMLElement, p: HTMLElement, text: Text;
  const original = new Map<string, PropertyDescriptor | undefined>();
  beforeEach(() => {
    document.body.innerHTML = '<div class="content"><p>عربي and wrapped text</p></div>';
    content = document.querySelector(".content")!;
    p = document.querySelector("p")!;
    text = p.firstChild as Text;
    for (const k of ["caretRangeFromPoint", "caretPositionFromPoint"])
      original.set(k, Object.getOwnPropertyDescriptor(document, k));
    const caret = document.createRange();
    caret.setStart(text, 4);
    Object.defineProperty(document, "caretRangeFromPoint", {
      configurable: true,
      value: vi.fn(() => caret),
    });
    Object.defineProperty(document, "caretPositionFromPoint", {
      configurable: true,
      value: undefined,
    });
    const rects = [new DOMRect(20, 20, 120, 20), new DOMRect(20, 45, 70, 20)];
    vi.spyOn(Range.prototype, "getClientRects").mockReturnValue(
      Object.assign(rects, { item: (i: number) => rects[i] ?? null }) as unknown as DOMRectList,
    );
  });
  afterEach(() => {
    for (const [key, desc] of original) {
      if (desc) Object.defineProperty(document, key, desc);
      else Reflect.deleteProperty(document, key);
    }
    vi.restoreAllMocks();
    document.body.innerHTML = "";
  });
  test("detects the text on both wrapped lines", () => {
    expect(isTextAtPoint(content, p, 60, 30)).toBe(true);
    expect(isTextAtPoint(content, p, 60, 55)).toBe(true);
  });
  test("nearest-caret snapping does not turn a blank margin into text", () => {
    expect(isTextAtPoint(content, p, 180, 30)).toBe(false);
    expect(isTextAtPoint(content, p, 120, 55)).toBe(false);
    expect(isTextAtPoint(content, p, 60, 42)).toBe(false);
  });
  test("uses the modern caret API", () => {
    Object.defineProperty(document, "caretPositionFromPoint", {
      configurable: true,
      value: () => ({ offsetNode: text }),
    });
    expect(isTextAtPoint(content, p, 60, 30)).toBe(true);
    expect(document.caretRangeFromPoint).not.toHaveBeenCalled();
  });
  test("measures text when caret APIs are absent", () => {
    Object.defineProperty(document, "caretRangeFromPoint", {
      configurable: true,
      value: undefined,
    });
    expect(isTextAtPoint(content, p, 60, 30)).toBe(true);
    expect(isTextAtPoint(content, p, 180, 30)).toBe(false);
  });
  test("zero-size text cannot start a selection gesture", () => {
    const rects = [new DOMRect(20, 20, 0, 20)];
    vi.mocked(Range.prototype.getClientRects).mockReturnValue(
      Object.assign(rects, { item: (i: number) => rects[i] ?? null }) as unknown as DOMRectList,
    );
    expect(isTextAtPoint(content, p, 20, 30)).toBe(false);
  });
});
