import { renderCoordinator } from "./render-coordinator";
import { releaseDestination } from "./scroll-destination";
import { t } from "./text";

export interface WheelZoomRequest {
  direction: "in" | "out";
  file: string;
  view?: string;
}
let callback: ((request: WheelZoomRequest) => void) | null = null;
let dispose: (() => void) | null = null;
let hideTimer: ReturnType<typeof setTimeout> | undefined;

export function onZoom(handler: (request: WheelZoomRequest) => void): void {
  callback = handler;
}

/** Display the authoritative current content zoom returned by Rust. */
export function showZoom(zoom: number, file?: string, view?: string): void {
  if (
    view !== undefined &&
    document
      .querySelector(".content [data-quietmark-loaded]")
      ?.getAttribute("data-quietmark-view") !== view
  )
    return;
  if (
    file !== undefined &&
    document
      .querySelector(".content [data-quietmark-loaded]")
      ?.getAttribute("data-quietmark-loaded") !== file
  )
    return;
  if (!Number.isFinite(zoom)) return;
  let notice = document.querySelector<HTMLElement>(".zoom-feedback");
  if (!notice) {
    notice = document.createElement("div");
    notice.className = "zoom-feedback";
    notice.setAttribute("role", "status");
    notice.setAttribute("aria-live", "polite");
    notice.setAttribute("aria-atomic", "true");
    document.body.append(notice);
  }
  notice.textContent = t("frontend.zoom.level", { percent: String(Math.round(zoom * 100)) });
  notice.classList.add("is-visible");
  clearTimeout(hideTimer);
  hideTimer = setTimeout(() => notice.classList.remove("is-visible"), 1000);
}

/** Capture before WebView2's browser zoom; ordinary wheels stay native. */
export function setupWheelZoom(): void {
  dispose?.();
  renderCoordinator.ignoreWithin(".zoom-feedback");
  let accumulated = 0;
  let lastAt = 0;
  let lastFile: string | null = null;
  let lastView: string | null = null;
  const wheel = (event: WheelEvent): void => {
    if (
      !event.ctrlKey ||
      event.altKey ||
      event.metaKey ||
      event.shiftKey ||
      !Number.isFinite(event.deltaY) ||
      event.deltaY === 0 ||
      !document.querySelector(".app-container")
    )
      return;
    event.preventDefault();
    event.stopImmediatePropagation();
    const viewer = document.querySelector(".content [data-quietmark-loaded]");
    const file = viewer?.getAttribute("data-quietmark-loaded");
    const view = viewer?.getAttribute("data-quietmark-view") ?? null;
    if (!file || !callback) return;
    const now = Date.now();
    if (
      file !== lastFile ||
      view !== lastView ||
      now - lastAt > 250 ||
      Math.sign(accumulated) !== Math.sign(event.deltaY)
    )
      accumulated = 0;
    lastFile = file;
    lastView = view;
    lastAt = now;
    if (event.deltaMode === 0 && Math.abs(event.deltaY) < 40) {
      accumulated += event.deltaY;
      if (Math.abs(accumulated) < 40) return;
    }
    accumulated = 0;
    releaseDestination();
    callback({ direction: event.deltaY < 0 ? "in" : "out", file, ...(view ? { view } : {}) });
  };
  document.addEventListener("wheel", wheel, { capture: true, passive: false });
  dispose = () => {
    document.removeEventListener("wheel", wheel, true);
    clearTimeout(hideTimer);
    document.querySelector(".zoom-feedback")?.remove();
  };
}

export function teardownWheelZoom(): void {
  dispose?.();
  dispose = null;
  callback = null;
}
