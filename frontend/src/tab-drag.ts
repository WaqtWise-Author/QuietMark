/** The native Windows mouse tracker owns release/cancel, even outside WebView2.
 * This module only paints the drag and chooses an in-window reorder target. */

export function tabDropTarget(id: number, x: number, y: number): number | null {
  const list = document.querySelector<HTMLElement>(".tab-list");
  if (!list) return null;
  const bounds = list.getBoundingClientRect();
  if (y < bounds.top || y > bounds.bottom || x < bounds.left || x > bounds.right) return null;
  const tabs = [...list.querySelectorAll<HTMLElement>(".document-tab")];
  const target =
    tabs.find((tab) => x <= tab.getBoundingClientRect().right) ?? tabs[tabs.length - 1];
  const targetId = Number(target?.dataset.tabId);
  return Number.isSafeInteger(targetId) && targetId > 0 && targetId !== id ? targetId : null;
}

export function cancelTabDrag(): void {
  document.body.classList.remove("tab-dragging");
  document
    .querySelectorAll(".tab-drag-source, .tab-drop-before, .tab-drop-after")
    .forEach((tab) => {
      tab.classList.remove("tab-drag-source", "tab-drop-before", "tab-drop-after");
    });
}

export function updateTabDrag(id: number, x: number, y: number): void {
  cancelTabDrag();
  const tabs = [...document.querySelectorAll<HTMLElement>(".document-tab")];
  const from = tabs.findIndex((tab) => Number(tab.dataset.tabId) === id);
  if (from < 0) return;
  document.body.classList.add("tab-dragging");
  tabs[from].classList.add("tab-drag-source");
  const target = tabDropTarget(id, x, y);
  const to = tabs.findIndex((tab) => Number(tab.dataset.tabId) === target);
  if (to >= 0) tabs[to].classList.add(from < to ? "tab-drop-after" : "tab-drop-before");
  const list = document.querySelector<HTMLElement>(".tab-list");
  if (list) {
    const bounds = list.getBoundingClientRect();
    if (y >= bounds.top && y <= bounds.bottom) {
      if (x > bounds.right - 28) list.scrollLeft += 14;
      else if (x < bounds.left + 28) list.scrollLeft -= 14;
    }
  }
}

export function finishTabDrag(id: number, x: number, y: number): number | null {
  const target = tabDropTarget(id, x, y);
  cancelTabDrag();
  return target;
}

declare global {
  interface Window {
    QuietMarkTabs?: {
      update: typeof updateTabDrag;
      finish: typeof finishTabDrag;
      cancel: typeof cancelTabDrag;
    };
  }
}

export function initTabDrag(): void {
  window.QuietMarkTabs = { update: updateTabDrag, finish: finishTabDrag, cancel: cancelTabDrag };
}
