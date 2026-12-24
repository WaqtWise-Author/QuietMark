import { test, expect, vi } from "vitest";
import { restoreCopyButton } from "./code-copy";
import { setup, onKeydown } from "./keyboard-interceptor";

test("Windows task switching stays outside reader navigation", () => {
  setup();
  const receive = vi.fn();
  onKeydown(receive);
  for (const mods of [{}, { shiftKey: true }, { ctrlKey: true }]) {
    const event = new KeyboardEvent("keydown", {
      key: "Tab",
      altKey: true,
      ...mods,
      bubbles: true,
      cancelable: true,
    });
    document.body.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(false);
  }
  expect(receive).not.toHaveBeenCalled();
  expect(document.body.classList.contains("keyboard-navigating")).toBe(false);
  document.dispatchEvent(new Event("compositionstart"));
  window.dispatchEvent(new Event("blur"));
  for (const mods of [{}, { ctrlKey: true }, { ctrlKey: true, shiftKey: true }]) {
    document.body.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Tab", bubbles: true, ...mods }),
    );
  }
  expect(receive).toHaveBeenCalledTimes(3);
});

test("copy only the selected block and reset after rapid clicks", async () => {
  vi.useFakeTimers();
  try {
    const copy = vi.fn();
    window.rustCopyText = copy;
    const root = document.createElement("div");
    root.innerHTML =
      '<pre><code>ignore</code></pre><pre data-original-content="other"><code>  <span>x</span> &lt; y\n\tend\n</code></pre>';
    const pre = root.querySelectorAll("pre")[1];
    restoreCopyButton(pre);
    restoreCopyButton(pre);
    expect(pre.querySelectorAll("button")).toHaveLength(1);
    const action = pre.querySelector("button")!;
    const original = action.innerHTML;
    action.click();
    await vi.advanceTimersByTimeAsync(500);
    action.click();
    await vi.advanceTimersByTimeAsync(1600);
    expect(copy.mock.calls).toEqual([["  x < y\n\tend\n"], ["  x < y\n\tend\n"]]);
    expect(action.classList.contains("copied")).toBe(true);
    await vi.advanceTimersByTimeAsync(400);
    expect(action.innerHTML).toBe(original);
  } finally {
    vi.useRealTimers();
    delete window.rustCopyText;
  }
});

test("a mouse press on the copy icon does not leave focus behind", () => {
  const pre = document.createElement("pre");
  pre.innerHTML = "<code>x</code>";
  restoreCopyButton(pre);
  const press = new MouseEvent("mousedown", { bubbles: true, cancelable: true });
  pre.querySelector("button")!.dispatchEvent(press);
  expect(press.defaultPrevented).toBe(true);
});
