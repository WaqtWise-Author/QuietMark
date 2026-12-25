import { afterEach, beforeAll, beforeEach, expect, test, vi } from "vitest";
import { onKeydown, setup } from "./keyboard-interceptor";

const receive = vi.fn();
beforeAll(() => setup());
beforeEach(() => {
  document.body.innerHTML =
    '<div class="header-find"><input class="search-input"><button>Next</button></div>';
  receive.mockClear();
  onKeydown(receive);
});
afterEach(() => {
  document.body.innerHTML = "";
});

function key(target: Element, value: string, options: KeyboardEventInit = {}): KeyboardEvent {
  const event = new KeyboardEvent("keydown", {
    key: value,
    bubbles: true,
    cancelable: true,
    ...options,
  });
  target.dispatchEvent(event);
  return event;
}

test("Enter and Shift+Enter are forwarded once with the search context", () => {
  const input = document.querySelector("input")!;
  key(input, "Enter");
  key(input, "Enter", { shiftKey: true });
  expect(receive).toHaveBeenCalledTimes(2);
  expect(receive).toHaveBeenNthCalledWith(
    1,
    expect.objectContaining({ key: "Enter", inSearchField: true, modifiers: 0 }),
  );
  expect(receive).toHaveBeenNthCalledWith(
    2,
    expect.objectContaining({ key: "Enter", inSearchField: true, modifiers: 512 }),
  );
});

test("Tab retains native focus navigation", () => {
  const input = document.querySelector("input")!;
  expect(key(input, "Tab").defaultPrevented).toBe(false);
  expect(key(input, "Tab", { shiftKey: true }).defaultPrevented).toBe(false);
});

test("IME confirmation and native button activation never duplicate Find actions", () => {
  key(document.querySelector("input")!, "Enter", { isComposing: true });
  key(document.querySelector("button")!, "Enter");
  key(document.querySelector("button")!, " ");
  expect(receive).not.toHaveBeenCalled();
});
