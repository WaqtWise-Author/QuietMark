import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { HIDDEN_CURSOR_CLASS, setupIdleCursor, teardownIdleCursor } from "./idle-cursor";
const hidden = (): boolean => document.documentElement.classList.contains(HIDDEN_CURSOR_CLASS);
const flush = async (): Promise<void> => {
  await new Promise<void>((resolve) => queueMicrotask(resolve));
};
describe("idle mouse cursor in distraction-free full screen", () => {
  let app: HTMLElement;
  beforeEach(() => {
    vi.useFakeTimers();
    document.body.innerHTML =
      '<div class="app-container distraction-free" data-cursor-hide-delay-ms="3000"><a href="#">read</a></div>';
    app = document.querySelector<HTMLElement>(".app-container")!;
    setupIdleCursor();
  });
  afterEach(() => {
    teardownIdleCursor();
    document.body.innerHTML = "";
    vi.useRealTimers();
  });
  const move = (x = 10): void => {
    document.dispatchEvent(new PointerEvent("pointermove", { clientX: x, pointerType: "mouse" }));
  };
  test("hides after three seconds, shows on movement and starts a fresh idle period", () => {
    vi.advanceTimersByTime(2999);
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(1);
    expect(hidden()).toBe(true);
    move();
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(2999);
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(1);
    expect(hidden()).toBe(true);
    move(20);
    expect(hidden()).toBe(false);
  });
  test("an event without movement does not reset inactivity", () => {
    move();
    vi.advanceTimersByTime(2000);
    move();
    vi.advanceTimersByTime(1000);
    expect(hidden()).toBe(true);
  });
  test("turning the option off reveals immediately and cancels pending hides", async () => {
    vi.advanceTimersByTime(3000);
    app.setAttribute("data-cursor-hide-delay-ms", "0");
    await flush();
    expect(hidden()).toBe(false);
    move();
    vi.advanceTimersByTime(20000);
    expect(hidden()).toBe(false);
  });
  test.each([1000, 10000])("uses a configured %i millisecond delay", async (delay) => {
    app.setAttribute("data-cursor-hide-delay-ms", String(delay));
    await flush();
    vi.advanceTimersByTime(delay - 1);
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(1);
    expect(hidden()).toBe(true);
  });
  test("leaving full screen restores the cursor and cancels the timer", async () => {
    vi.advanceTimersByTime(3000);
    app.classList.remove("distraction-free");
    await flush();
    expect(hidden()).toBe(false);
    move();
    vi.advanceTimersByTime(20000);
    expect(hidden()).toBe(false);
  });
  test("does not hide while selecting or dragging", () => {
    document.dispatchEvent(new PointerEvent("pointerdown"));
    vi.advanceTimersByTime(10000);
    expect(hidden()).toBe(false);
    window.dispatchEvent(new PointerEvent("pointerup"));
    vi.advanceTimersByTime(3000);
    expect(hidden()).toBe(true);
  });
  test("reveals on blur and restarts on focus", () => {
    vi.advanceTimersByTime(3000);
    window.dispatchEvent(new Event("blur"));
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(10000);
    expect(hidden()).toBe(false);
    window.dispatchEvent(new Event("focus"));
    vi.advanceTimersByTime(3000);
    expect(hidden()).toBe(true);
  });
  test("keeps menus usable and restarts after they close", async () => {
    const menu = document.createElement("div");
    menu.className = "context-menu";
    vi.advanceTimersByTime(3000);
    app.append(menu);
    await flush();
    expect(hidden()).toBe(false);
    vi.advanceTimersByTime(10000);
    expect(hidden()).toBe(false);
    menu.remove();
    await flush();
    vi.advanceTimersByTime(3000);
    expect(hidden()).toBe(true);
  });
  test("reinitializing and tearing down cancels timers", () => {
    setupIdleCursor();
    vi.advanceTimersByTime(3000);
    expect(hidden()).toBe(true);
    teardownIdleCursor();
    expect(hidden()).toBe(false);
    move();
    vi.advanceTimersByTime(10000);
    expect(hidden()).toBe(false);
  });
  test("exported pages never hide the pointer", async () => {
    app.remove();
    await flush();
    move();
    vi.advanceTimersByTime(20000);
    expect(hidden()).toBe(false);
  });
});
