import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { HAND_READY, HAND_DRAGGING, setupReaderHand, teardownReaderHand } from "./reader-hand";
import { setupIdleCursor, teardownIdleCursor, HIDDEN_CURSOR_CLASS } from "./idle-cursor";
import * as destination from "./scroll-destination";
const has = (key: string): boolean => document.documentElement.classList.contains(key);
const flush = async (): Promise<void> => {
  await new Promise<void>((resolve) => queueMicrotask(resolve));
};
describe("hand scrolling in full screen", () => {
  let content: HTMLElement, p: HTMLElement;
  const originals = new Map<string, PropertyDescriptor | undefined>();
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.innerHTML =
      '<div class="app-container distraction-free" data-cursor-hide-delay-ms="3000"><div class="main-area distraction-free"><div class="content"><div data-quietmark-loaded="reading.md"><article class="markdown-body"><p>A line of text</p><a href="#"><span>Link</span></a><table><tbody><tr><td>Cell</td></tr></tbody></table><button>Copy</button><pre>Code</pre><img src="test.png"></article></div></div></div></div>';
    content = document.querySelector(".content")!;
    p = document.querySelector("p")!;
    Object.defineProperties(content, {
      scrollHeight: { value: 2000, configurable: true },
      clientHeight: { value: 400, configurable: true },
    });
    content.scrollTop = 500;
    vi.spyOn(content, "scrollTo").mockImplementation(
      (options: ScrollToOptions | number, y?: number) => {
        content.scrollTop = typeof options === "number" ? (y ?? 0) : (options.top ?? 0);
      },
    );
    let captured = false;
    content.setPointerCapture = vi.fn(() => {
      captured = true;
    });
    content.hasPointerCapture = vi.fn(() => captured);
    content.releasePointerCapture = vi.fn(() => {
      captured = false;
    });
    for (const key of ["caretRangeFromPoint", "caretPositionFromPoint", "elementFromPoint"])
      originals.set(key, Object.getOwnPropertyDescriptor(document, key));
    const caret = document.createRange();
    caret.setStart(p.firstChild!, 0);
    Object.defineProperty(document, "caretRangeFromPoint", {
      configurable: true,
      value: () => caret,
    });
    Object.defineProperty(document, "caretPositionFromPoint", {
      configurable: true,
      value: undefined,
    });
    Object.defineProperty(document, "elementFromPoint", {
      configurable: true,
      value: () => content,
    });
    const rects = [new DOMRect(20, 20, 100, 20)];
    vi.spyOn(Range.prototype, "getClientRects").mockReturnValue(
      Object.assign(rects, { item: (i: number) => rects[i] ?? null }) as unknown as DOMRectList,
    );
    vi.spyOn(destination, "releaseDestination");
    setupReaderHand();
  });
  afterEach(() => {
    teardownReaderHand();
    teardownIdleCursor();
    for (const [key, desc] of originals) {
      if (desc) Object.defineProperty(document, key, desc);
      else Reflect.deleteProperty(document, key);
    }
    vi.restoreAllMocks();
    vi.useRealTimers();
    document.body.innerHTML = "";
  });
  const pointer = (
    type: string,
    options: PointerEventInit = {},
    target: Element | Window = content,
  ): PointerEvent => {
    const event = new PointerEvent(type, {
      bubbles: true,
      cancelable: true,
      pointerType: "mouse",
      pointerId: 1,
      isPrimary: true,
      clientX: 200,
      clientY: 200,
      ...options,
    });
    target.dispatchEvent(event);
    return event;
  };
  test("blank margins show a hand while actual text keeps selection", () => {
    pointer("pointermove");
    expect(has(HAND_READY)).toBe(true);
    pointer("pointermove", { clientX: 50, clientY: 30 }, p);
    expect(has(HAND_READY)).toBe(false);
    expect(
      pointer("pointerdown", { clientX: 50, clientY: 30, buttons: 1 }, p).defaultPrevented,
    ).toBe(false);
    expect(has(HAND_DRAGGING)).toBe(false);
  });
  test("blank space after a line can be grabbed within a paragraph", () => {
    expect(pointer("pointerdown", { buttons: 1 }, p).defaultPrevented).toBe(true);
    expect(has(HAND_DRAGGING)).toBe(true);
  });
  test("drag follows the hand both ways then stops on release", () => {
    pointer("pointerdown", { buttons: 1 });
    expect(content.setPointerCapture).toHaveBeenCalledWith(1);
    expect(destination.releaseDestination).toHaveBeenCalledOnce();
    pointer("pointermove", { buttons: 1, clientY: 250 });
    expect(content.scrollTop).toBe(450);
    pointer("pointermove", { buttons: 1, clientY: 150 });
    expect(content.scrollTop).toBe(550);
    pointer("pointerup", {}, window);
    expect(has(HAND_DRAGGING)).toBe(false);
    expect(content.releasePointerCapture).toHaveBeenCalledWith(1);
    pointer("pointermove", { clientY: 100 });
    expect(content.scrollTop).toBe(550);
  });
  test("clamps at boundaries and reverses without an overshoot dead zone", () => {
    content.scrollTop = 10;
    pointer("pointerdown", { buttons: 1 });
    pointer("pointermove", { buttons: 1, clientY: 400 });
    expect(content.scrollTop).toBe(0);
    pointer("pointermove", { buttons: 1, clientY: 390 });
    expect(content.scrollTop).toBe(10);
    content.scrollTop = 1595;
    pointer("pointermove", { buttons: 1, clientY: 300 });
    expect(content.scrollTop).toBe(1600);
  });
  test.each(["a span", "button", "table td", "pre", "img"])(
    "preserves %s interactions",
    (selector) => {
      const target = document.querySelector(selector)!;
      pointer("pointermove", {}, target);
      expect(has(HAND_READY)).toBe(false);
      expect(pointer("pointerdown", { buttons: 1 }, target).defaultPrevented).toBe(false);
      expect(has(HAND_DRAGGING)).toBe(false);
    },
  );
  test.each([
    { button: 1 },
    { button: 2 },
    { pointerType: "touch" },
    { pointerType: "pen" },
    { ctrlKey: true },
    { shiftKey: true },
  ])("ignores gesture %j", (options) => {
    expect(pointer("pointerdown", { buttons: 1, ...options }).defaultPrevented).toBe(false);
    expect(has(HAND_DRAGGING)).toBe(false);
  });
  test("normal mode and unloaded documents do not enable panning", () => {
    document.querySelector(".main-area")!.classList.remove("distraction-free");
    pointer("pointermove");
    pointer("pointerdown", { buttons: 1 });
    expect(has(HAND_DRAGGING)).toBe(false);
    expect(has(HAND_READY)).toBe(false);
    document.querySelector(".main-area")!.classList.add("distraction-free");
    document.querySelector("[data-quietmark-loaded]")!.removeAttribute("data-quietmark-loaded");
    pointer("pointerdown", { buttons: 1 });
    expect(has(HAND_DRAGGING)).toBe(false);
  });
  test("document changes and fullscreen exit cancel an ongoing drag", async () => {
    pointer("pointerdown", { buttons: 1 });
    document
      .querySelector("[data-quietmark-loaded]")!
      .setAttribute("data-quietmark-loaded", "next.md");
    await flush();
    expect(has(HAND_DRAGGING)).toBe(false);
    pointer("pointerdown", { buttons: 1 });
    document.querySelector(".main-area")!.classList.remove("distraction-free");
    await flush();
    expect(has(HAND_DRAGGING)).toBe(false);
  });
  test.each(["blur", "pointercancel", "lostpointercapture"])("cancels on %s", (event) => {
    pointer("pointerdown", { buttons: 1 });
    if (event === "blur") window.dispatchEvent(new Event(event));
    else pointer(event, {}, window);
    expect(has(HAND_DRAGGING)).toBe(false);
    expect(has(HAND_READY)).toBe(false);
  });
  test("Escape first cancels the drag while retaining full screen", () => {
    pointer("pointerdown", { buttons: 1 });
    const escape = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    const next = vi.fn();
    document.addEventListener("keydown", next);
    document.dispatchEvent(escape);
    document.removeEventListener("keydown", next);
    expect(escape.defaultPrevented).toBe(true);
    expect(next).not.toHaveBeenCalled();
    expect(has(HAND_DRAGGING)).toBe(false);
    expect(document.querySelector(".main-area.distraction-free")).not.toBeNull();
  });
  test("suppresses the click following a drag but retains the next real click", () => {
    pointer("pointerdown", { buttons: 1 });
    pointer("pointermove", { buttons: 1, clientY: 250 });
    pointer("pointerup", {}, window);
    const click = new MouseEvent("click", { bubbles: true, cancelable: true });
    content.dispatchEvent(click);
    expect(click.defaultPrevented).toBe(true);
    pointer("pointerdown", { clientX: 50, clientY: 30, buttons: 1 }, p);
    const next = new MouseEvent("click", { bubbles: true, cancelable: true });
    p.dispatchEvent(next);
    expect(next.defaultPrevented).toBe(false);
  });
  test("idle cursor stays visible during dragging and hides three seconds after release", () => {
    setupIdleCursor();
    pointer("pointermove");
    vi.advanceTimersByTime(3000);
    expect(has(HIDDEN_CURSOR_CLASS)).toBe(true);
    pointer("pointerdown", { buttons: 1 });
    expect(has(HIDDEN_CURSOR_CLASS)).toBe(false);
    pointer("pointermove", { buttons: 1, clientY: 250 });
    vi.advanceTimersByTime(10000);
    expect(has(HIDDEN_CURSOR_CLASS)).toBe(false);
    pointer("pointerup", {}, window);
    vi.advanceTimersByTime(2999);
    expect(has(HIDDEN_CURSOR_CLASS)).toBe(false);
    vi.advanceTimersByTime(1);
    expect(has(HIDDEN_CURSOR_CLASS)).toBe(true);
  });
  test("opening a menu cancels panning", async () => {
    pointer("pointerdown", { buttons: 1 });
    const menu = document.createElement("div");
    menu.className = "context-menu";
    document.body.append(menu);
    await flush();
    expect(has(HAND_DRAGGING)).toBe(false);
  });
  test("scroll or DOM changes while selecting text never switch to a grab cursor", async () => {
    pointer("pointerdown", { buttons: 1, clientX: 50, clientY: 30 }, p);
    pointer("pointermove", { buttons: 1 });
    content.dispatchEvent(new Event("scroll"));
    vi.advanceTimersByTime(20);
    expect(has(HAND_READY)).toBe(false);
    const span = document.createElement("span");
    p.append(span);
    await flush();
    vi.advanceTimersByTime(20);
    expect(has(HAND_READY)).toBe(false);
    pointer("pointerup", {}, window);
  });
  test("reinitialization and teardown release capture and remove listeners", () => {
    pointer("pointerdown", { buttons: 1 });
    setupReaderHand();
    expect(has(HAND_DRAGGING)).toBe(false);
    teardownReaderHand();
    expect(pointer("pointerdown", { buttons: 1 }).defaultPrevented).toBe(false);
  });
});
