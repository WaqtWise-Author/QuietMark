import { afterEach, beforeEach, describe, expect, test, vi } from "vitest";
import { down, up, pageDown, halfPageUp, reset } from "./scroll-controller";

describe("document scrolling", () => {
  let content: HTMLElement;
  beforeEach(() => {
    document.body.innerHTML =
      '<div class="content"><article class="markdown-body"><p>one</p></article></div>';
    content = document.querySelector<HTMLElement>(".content")!;
    Object.defineProperty(content, "clientHeight", { value: 800 });
    vi.spyOn(content, "scrollBy").mockImplementation(() => {});
    vi.spyOn(content, "scrollTo").mockImplementation(() => {});
  });
  afterEach(() => {
    vi.restoreAllMocks();
    document.body.innerHTML = "";
  });
  test("line keys scroll in either direction", () => {
    down();
    up();
    expect(content.scrollBy).toHaveBeenNthCalledWith(1, { top: 60, behavior: "smooth" });
    expect(content.scrollBy).toHaveBeenNthCalledWith(2, { top: -60, behavior: "smooth" });
  });
  test("page keys use the viewport height", () => {
    pageDown();
    halfPageUp();
    expect(content.scrollBy).toHaveBeenNthCalledWith(1, { top: 800, behavior: "smooth" });
    expect(content.scrollBy).toHaveBeenNthCalledWith(2, { top: -400, behavior: "smooth" });
  });
  test("replacing the document resets immediately", () => {
    reset();
    expect(content.scrollTo).toHaveBeenCalledWith(0, 0);
  });
  test("keys are harmless without a content pane", () => {
    document.body.innerHTML = "";
    expect(() => {
      down();
      up();
      pageDown();
      halfPageUp();
      reset();
    }).not.toThrow();
  });
});
