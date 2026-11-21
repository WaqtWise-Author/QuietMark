import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { onZoom, setupWheelZoom, showZoom, teardownWheelZoom } from "./wheel-zoom";
describe("Ctrl+wheel document zoom", () => {
  const callback = vi.fn();
  let target: HTMLElement;
  beforeEach(() => {
    vi.useFakeTimers();
    callback.mockClear();
    document.body.innerHTML =
      '<div class="app-container"><aside>Panel</aside><div class="content"><article data-quietmark-loaded="reading.md">Text</article></div></div>';
    target = document.querySelector("article")!;
    onZoom(callback);
    setupWheelZoom();
  });
  afterEach(() => {
    teardownWheelZoom();
    vi.useRealTimers();
    document.body.innerHTML = "";
  });
  const wheel = (deltaY: number, options: WheelEventInit = {}, element = target): WheelEvent => {
    const e = new WheelEvent("wheel", {
      bubbles: true,
      cancelable: true,
      ctrlKey: true,
      deltaY,
      ...options,
    });
    // happy-dom's WheelEvent omits MouseEvent modifier fields. Supply the
    // browser contract explicitly at this test-environment boundary.
    for (const [key, value] of Object.entries({
      ctrlKey: true,
      altKey: false,
      metaKey: false,
      shiftKey: false,
      ...options,
    })) {
      if (["ctrlKey", "altKey", "metaKey", "shiftKey"].includes(key))
        Object.defineProperty(e, key, { value });
    }
    element.dispatchEvent(e);
    return e;
  };
  test("up/down map to the displayed file and prevent browser zoom", () => {
    expect(wheel(-100).defaultPrevented).toBe(true);
    expect(wheel(100).defaultPrevented).toBe(true);
    expect(callback.mock.calls).toEqual([
      [{ direction: "in", file: "reading.md" }],
      [{ direction: "out", file: "reading.md" }],
    ]);
  });
  test("same-file views have separate wheel requests and accumulated deltas", () => {
    target.setAttribute("data-quietmark-view", "1:1");
    wheel(-30);
    target.setAttribute("data-quietmark-view", "2:2");
    wheel(-20);
    expect(callback).not.toHaveBeenCalled();
    wheel(-20);
    expect(callback).toHaveBeenCalledWith({
      direction: "in",
      file: "reading.md",
      view: "2:2",
    });
    showZoom(1.2, "reading.md", "1:1");
    expect(document.querySelector(".zoom-feedback")).toBeNull();
  });
  test("ordinary wheels and other modifiers retain native behavior", () => {
    for (const opts of [
      { ctrlKey: false },
      { altKey: true },
      { metaKey: true },
      { shiftKey: true },
    ])
      expect(wheel(-100, opts).defaultPrevented).toBe(false);
    expect(wheel(0).defaultPrevented).toBe(false);
    expect(callback).not.toHaveBeenCalled();
  });
  test("hovering the panel still changes document zoom", () => {
    wheel(-120, {}, document.querySelector<HTMLElement>("aside")!);
    expect(callback).toHaveBeenCalledWith({ direction: "in", file: "reading.md" });
  });
  test("works in full screen", () => {
    document.querySelector(".app-container")!.classList.add("distraction-free");
    wheel(-120);
    expect(callback).toHaveBeenCalledOnce();
  });
  test("prevents duplicate native/nested handling", () => {
    const nested = vi.fn();
    target.addEventListener("wheel", nested);
    wheel(-100);
    expect(callback).toHaveBeenCalledOnce();
    expect(nested).not.toHaveBeenCalled();
  });
  test("smooth deltas accumulate into one step", () => {
    for (let i = 0; i < 7; i++) wheel(-5);
    expect(callback).not.toHaveBeenCalled();
    wheel(-5);
    expect(callback).toHaveBeenCalledOnce();
  });
  test("reversal and pauses reset partial smooth motion", () => {
    wheel(-30);
    wheel(20);
    expect(callback).not.toHaveBeenCalled();
    vi.advanceTimersByTime(300);
    wheel(20);
    expect(callback).not.toHaveBeenCalled();
    wheel(20);
    expect(callback).toHaveBeenCalledWith({ direction: "out", file: "reading.md" });
  });
  test.each([1, 2])("supports wheel delta mode %i", (deltaMode) => {
    wheel(-1, { deltaMode });
    expect(callback).toHaveBeenCalledOnce();
  });
  test("tab changes reset pending deltas and tag new requests", () => {
    wheel(-30);
    target.setAttribute("data-quietmark-loaded", "next.md");
    wheel(-20);
    expect(callback).not.toHaveBeenCalled();
    wheel(-20);
    expect(callback).toHaveBeenCalledWith({ direction: "in", file: "next.md" });
  });
  test("loading or Welcome does not emit document changes", () => {
    target.removeAttribute("data-quietmark-loaded");
    expect(wheel(-100).defaultPrevented).toBe(true);
    expect(callback).not.toHaveBeenCalled();
  });
  test("standalone pages and media windows retain their wheel behavior", () => {
    document.querySelector(".app-container")!.classList.remove("app-container");
    expect(wheel(-100).defaultPrevented).toBe(false);
    expect(callback).not.toHaveBeenCalled();
  });
  test("shows the applied percentage until one second after the last update", () => {
    showZoom(1.1);
    const notice = document.querySelector(".zoom-feedback")!;
    expect(notice.textContent).toBe("Zoom 110%");
    expect(notice.getAttribute("role")).toBe("status");
    vi.advanceTimersByTime(800);
    showZoom(1.2);
    expect(notice.textContent).toBe("Zoom 120%");
    vi.advanceTimersByTime(999);
    expect(notice.classList.contains("is-visible")).toBe(true);
    vi.advanceTimersByTime(1);
    expect(notice.classList.contains("is-visible")).toBe(false);
    expect(document.querySelectorAll(".zoom-feedback")).toHaveLength(1);
  });
  test("late feedback from an old document cannot display the wrong zoom", () => {
    showZoom(1.2, "old.md");
    expect(document.querySelector(".zoom-feedback")).toBeNull();
    showZoom(1.3, "reading.md");
    expect(document.querySelector(".zoom-feedback")?.textContent).toBe("Zoom 130%");
  });
  test("reinitialization avoids duplicate listeners and teardown restores the browser", () => {
    setupWheelZoom();
    wheel(-100);
    expect(callback).toHaveBeenCalledOnce();
    showZoom(1);
    teardownWheelZoom();
    expect(document.querySelector(".zoom-feedback")).toBeNull();
    expect(wheel(-100).defaultPrevented).toBe(false);
  });
});
