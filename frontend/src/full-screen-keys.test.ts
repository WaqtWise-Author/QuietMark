import { afterEach, beforeAll, beforeEach, describe, expect, test, vi } from "vitest";
import { onKeydown, pause, resume, setup } from "./keyboard-interceptor";

beforeAll(() => setup());
beforeEach(() => {
  document.body.innerHTML = "";
  resume();
});
afterEach(() => pause());

function key(target: HTMLElement, value: string, overrides: KeyboardEventInit = {}) {
  const event = new KeyboardEvent("keydown", {
    key: value,
    bubbles: true,
    cancelable: true,
    ...overrides,
  });
  target.dispatchEvent(event);
  return event;
}

describe("native full-screen keys", () => {
  test("full-screen Escape still exits while a shortcut recorder pauses ordinary bindings", () => {
    document.body.innerHTML = '<main class="main-area distraction-free"><input></main>';
    const receive = vi.fn();
    onKeydown(receive);
    pause();
    key(document.querySelector("input")!, "Escape");
    expect(receive).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ key: "Escape" }));
  });

  test("the Contents disclosure keeps native keyboard activation", () => {
    document.body.innerHTML = '<button class="contents-gutter-toggle"></button>';
    const receive = vi.fn();
    onKeydown(receive);
    const button = document.querySelector("button")!;
    expect(key(button, "Enter").defaultPrevented).toBe(false);
    expect(key(button, " ").defaultPrevented).toBe(false);
    expect(receive).not.toHaveBeenCalled();
  });

  test("Enter on a selected Contents row does not also toggle the disclosure", () => {
    document.body.innerHTML =
      '<button class="contents-gutter-toggle"></button><nav class="contents-toc open"><button class="keyboard-focused"></button></nav>';
    const receive = vi.fn();
    onKeydown(receive);
    expect(key(document.querySelector("button")!, "Enter").defaultPrevented).toBe(true);
    expect(receive).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ key: "Enter" }));
  });

  test.each(["textarea", "input", "select"])(
    "full-screen Escape reaches Rust from %s despite stopped bubbling",
    (tag) => {
      document.body.innerHTML = `<main class="main-area distraction-free"><${tag}></${tag}></main>`;
      const field = document.querySelector<HTMLElement>(tag)!;
      field.addEventListener("keydown", (event) => event.stopPropagation());
      const receive = vi.fn();
      onKeydown(receive);
      expect(key(field, "Escape").defaultPrevented).toBe(true);
      expect(receive).toHaveBeenCalledExactlyOnceWith(
        expect.objectContaining({ key: "Escape", modifiers: 0, repeat: false }),
      );
    },
  );

  test("full-screen Escape is forwarded once even while a menu is open", () => {
    document.body.innerHTML =
      '<main class="main-area distraction-free"><div class="context-menu"></div></main>';
    const receive = vi.fn();
    onKeydown(receive);
    key(document.body, "Escape");
    expect(receive).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ key: "Escape", overlayOpen: true }),
    );
  });

  test("Escape outside full screen leaves ordinary editable fields alone", () => {
    const receive = vi.fn();
    onKeydown(receive);
    const field = document.createElement("textarea");
    document.body.append(field);
    expect(key(field, "Escape").defaultPrevented).toBe(false);
    expect(receive).not.toHaveBeenCalled();
  });

  test("modified Escape is not the full-screen exit key", () => {
    document.body.innerHTML =
      '<main class="main-area distraction-free"><textarea></textarea></main>';
    const receive = vi.fn();
    onKeydown(receive);
    key(document.querySelector("textarea")!, "Escape", { ctrlKey: true });
    expect(receive).not.toHaveBeenCalled();
  });

  test("F11 reaches Rust from an editable note and suppresses browser full screen", () => {
    const receive = vi.fn();
    onKeydown(receive);
    const note = document.createElement("textarea");
    document.body.append(note);
    const event = key(note, "F11");
    expect(event.defaultPrevented).toBe(true);
    expect(receive).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ key: "F11", modifiers: 0, repeat: false }),
    );
  });

  test("typing into an editable note is never converted into reading shortcuts", () => {
    const receive = vi.fn();
    onKeydown(receive);
    const note = document.createElement("textarea");
    document.body.append(note);
    key(note, "j");
    expect(receive).not.toHaveBeenCalled();
  });

  test("Escape records the open menu before asynchronous dismissal", () => {
    const receive = vi.fn();
    onKeydown(receive);
    const menu = document.createElement("div");
    menu.className = "content-context-menu context-menu";
    document.body.append(menu);
    key(document.body, "Escape");
    expect(receive).toHaveBeenCalledExactlyOnceWith(
      expect.objectContaining({ key: "Escape", overlayOpen: true }),
    );
  });

  test("Escape without a menu is free to exit full screen", () => {
    const receive = vi.fn();
    onKeydown(receive);
    key(document.body, "Escape");
    expect(receive.mock.calls[0][0].overlayOpen).toBeUndefined();
  });

  test("holding F11 is marked as repeat so the native bridge can ignore it", () => {
    const receive = vi.fn();
    onKeydown(receive);
    const event = key(document.body, "F11", { repeat: true });
    expect(event.defaultPrevented).toBe(true);
    expect(receive.mock.calls[0][0].repeat).toBe(true);
  });
});

describe("tab controls own their native keys", () => {
  test.each(["tab-select", "tab-close", "tab-menu-item", "tab-add", "field-clear"])(
    "Enter and Space on %s never invoke reader commands",
    (name) => {
      document.body.innerHTML = `<button class="${name}"><span>Action</span></button>`;
      const receive = vi.fn();
      onKeydown(receive);
      const target = document.querySelector("span")!;
      expect(key(target, "Enter").defaultPrevented).toBe(false);
      expect(key(target, " ").defaultPrevented).toBe(false);
      expect(receive).not.toHaveBeenCalled();
    },
  );
  test("arrows stay in the tab strip while global shortcuts remain available", () => {
    document.body.innerHTML = '<button class="tab-select"></button>';
    const receive = vi.fn();
    onKeydown(receive);
    const button = document.querySelector("button")!;
    key(button, "ArrowRight");
    key(button, "Home");
    key(button, "F10", { shiftKey: true });
    expect(receive).not.toHaveBeenCalled();
    key(button, "F11");
    expect(receive).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ key: "F11" }));
  });
});
