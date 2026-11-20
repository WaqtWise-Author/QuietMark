import { beforeEach, describe, expect, it } from "vitest";
import { cancelTabDrag, finishTabDrag, tabDropTarget, updateTabDrag } from "./tab-drag";

function rect(left: number, width: number): DOMRect {
  return {
    x: left,
    y: 0,
    left,
    right: left + width,
    top: 0,
    bottom: 40,
    width,
    height: 40,
    toJSON() {},
  } as DOMRect;
}

beforeEach(() => {
  document.body.innerHTML = `<div class="tab-list">${[1, 2, 3].map((id) => `<div class="document-tab" data-tab-id="${id}"></div>`).join("")}</div>`;
  const list = document.querySelector<HTMLElement>(".tab-list")!;
  list.getBoundingClientRect = () => rect(0, 600);
  list.querySelectorAll<HTMLElement>(".document-tab").forEach((tab, i) => {
    tab.getBoundingClientRect = () => rect(i * 180, 180);
  });
});

describe("tab dragging", () => {
  it("reorders in either direction using stable tab IDs", () => {
    expect(tabDropTarget(1, 420, 20)).toBe(3);
    expect(tabDropTarget(3, 40, 20)).toBe(1);
  });
  it("ignores clicks, the source itself, and releases over document content", () => {
    expect(tabDropTarget(1, 40, 20)).toBeNull();
    expect(tabDropTarget(1, 220, 300)).toBeNull();
    expect(tabDropTarget(1, -20, 20)).toBeNull();
    expect(tabDropTarget(1, 620, 20)).toBeNull();
  });
  it("drops after the final tab when there is empty strip space", () => {
    expect(tabDropTarget(1, 580, 20)).toBe(3);
  });
  it("paints direction and clears every drag marker on release", () => {
    updateTabDrag(1, 420, 20);
    expect(document.body.classList.contains("tab-dragging")).toBe(true);
    expect(document.querySelector('[data-tab-id="3"]')?.classList.contains("tab-drop-after")).toBe(
      true,
    );
    expect(finishTabDrag(1, 420, 20)).toBe(3);
    expect(document.querySelector(".tab-drop-after, .tab-drag-source")).toBeNull();
    expect(document.body.classList.contains("tab-dragging")).toBe(false);
  });
  it("marks the leading edge when dragging left and cancels on Escape", () => {
    updateTabDrag(3, 40, 20);
    expect(document.querySelector('[data-tab-id="1"]')?.classList.contains("tab-drop-before")).toBe(
      true,
    );
    cancelTabDrag();
    expect(document.querySelector(".tab-drop-before, .tab-drag-source")).toBeNull();
  });
  it("does not reorder a tab closed during a drag", () => {
    document.querySelector('[data-tab-id="1"]')?.remove();
    updateTabDrag(1, 420, 20);
    expect(document.body.classList.contains("tab-dragging")).toBe(false);
  });
  it("keeps dragging after horizontal autoscroll", () => {
    const list = document.querySelector<HTMLElement>(".tab-list")!;
    list.scrollLeft = 0;
    updateTabDrag(1, 590, 20);
    expect(list.scrollLeft).toBe(14);
  });
});
