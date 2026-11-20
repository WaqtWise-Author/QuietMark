import { expect, test, vi } from "vitest";
import { setup as setupKeyboard, onKeydown, pause } from "./keyboard-interceptor";
import { setupReaderHand, teardownReaderHand, HAND_DRAGGING } from "./reader-hand";
vi.mock("./text-hit-test", () => ({ isTextAtPoint: () => false }));
test("hand drag Escape runs before the existing fullscreen keyboard capture", () => {
  document.body.innerHTML =
    '<div class="main-area distraction-free"><div class="content"><article data-quietmark-loaded="reading.md">Document</article></div></div>';
  const content = document.querySelector<HTMLElement>(".content")!;
  vi.spyOn(content, "scrollTo").mockImplementation(() => {});
  const receive = vi.fn();
  // Match the production ordering: runtime keyboard setup precedes desktop hand setup.
  setupKeyboard();
  onKeydown(receive);
  setupReaderHand();
  try {
    content.dispatchEvent(
      new PointerEvent("pointerdown", {
        pointerId: 1,
        pointerType: "mouse",
        isPrimary: true,
        button: 0,
        buttons: 1,
        clientX: 200,
        clientY: 200,
        bubbles: true,
        cancelable: true,
      }),
    );
    expect(document.documentElement.classList.contains(HAND_DRAGGING)).toBe(true);
    document.body.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }),
    );
    expect(receive).not.toHaveBeenCalled();
    expect(document.documentElement.classList.contains(HAND_DRAGGING)).toBe(false);
    document.body.dispatchEvent(
      new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }),
    );
    expect(receive).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ key: "Escape" }));
  } finally {
    teardownReaderHand();
    pause();
    vi.restoreAllMocks();
    document.body.innerHTML = "";
  }
});
