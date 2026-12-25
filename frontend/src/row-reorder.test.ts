import { beforeAll, beforeEach, describe, expect, test, vi } from "vitest";

import { onMove, rowMove, setup } from "./row-reorder";

const ROWS = [0, 40, 80].map((top) => ({ top, height: 40 }));

describe("rowMove", () => {
  test("reaches every place in the list, the first and the last included", () => {
    expect(rowMove(ROWS, 2, 5)).toEqual({ from: 2, to: 0, after: false });
    expect(rowMove(ROWS, 2, 50)).toEqual({ from: 2, to: 1, after: false });
    expect(rowMove(ROWS, 0, 70)).toEqual({ from: 0, to: 2, after: false });
    expect(rowMove(ROWS, 0, 115)).toEqual({ from: 0, to: 2, after: true });
  });

  test("leaves a row alone on either side of where it is", () => {
    for (const y of [30, 60, 90]) {
      expect(rowMove(ROWS, 1, y)).toBeNull();
    }
  });

  test("takes the room an open folder's rows stand in for the gap after it", () => {
    const open = [
      { top: 0, height: 40 },
      { top: 300, height: 40 },
      { top: 340, height: 40 },
    ];
    expect(rowMove(open, 2, 200)).toEqual({ from: 2, to: 1, after: false });
  });
});

describe("dragging", () => {
  const moved = vi.fn<(move: unknown) => void>();
  const clicked = vi.fn<() => void>();
  let rows: HTMLElement[];

  function pointer(type: string, y: number, buttons = 1, on: Element = rows[0]): void {
    const event = new MouseEvent(type, { clientX: 10, clientY: y, buttons, bubbles: true });
    Object.defineProperty(event, "pointerId", { value: 1 });
    on.dispatchEvent(event);
  }

  beforeAll(setup);
  beforeEach(() => {
    vi.clearAllMocks();
    document.body.innerHTML = ROWS.map(
      () => `<div data-reorder-row><span>row</span><button>x</button></div>`,
    ).join("");
    rows = [...document.querySelectorAll<HTMLElement>("[data-reorder-row]")];
    rows.forEach((row, i) => {
      row.getBoundingClientRect = () => new DOMRect(0, i * 40, 200, 40);
      row.addEventListener("click", clicked);
    });
    onMove(moved);
  });

  test("hands over the move and keeps its last click from the row", () => {
    pointer("pointerdown", 20);
    pointer("pointermove", 110);
    expect(rows[2].classList.contains("left-sidebar-drop-after")).toBe(true);
    pointer("pointerup", 110, 0);
    rows[0].click();

    expect(moved).toHaveBeenCalledExactlyOnceWith({ from: 0, to: 2, after: true });
    expect(clicked).not.toHaveBeenCalled();
    expect(document.querySelector(".dragging, .left-sidebar-drop-after")).toBeNull();
    expect(document.body.classList.contains("row-dragging")).toBe(false);
  });

  test("a press that hardly moves is still a click", () => {
    pointer("pointerdown", 20);
    pointer("pointermove", 23);
    pointer("pointerup", 23, 0);
    rows[0].click();

    expect(moved).not.toHaveBeenCalled();
    expect(clicked).toHaveBeenCalledOnce();
  });

  test("Escape puts the row back, and the release that follows does nothing", () => {
    pointer("pointerdown", 20);
    pointer("pointermove", 110);
    document.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    pointer("pointerup", 110, 0);
    rows[0].click();

    expect(moved).not.toHaveBeenCalled();
    expect(clicked).not.toHaveBeenCalled();
  });

  test("a button in the row, and a release the page missed, start and end nothing", () => {
    pointer("pointerdown", 20, 1, rows[0].querySelector("button")!);
    pointer("pointermove", 110);
    pointer("pointerdown", 20);
    pointer("pointermove", 110, 0);
    pointer("pointerup", 110, 0);

    expect(moved).not.toHaveBeenCalled();
  });
});
