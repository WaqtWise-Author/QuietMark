import { releaseDestination } from "./scroll-destination";
import { isTextAtPoint } from "./text-hit-test";

export const HAND_READY = "reader-hand-ready";
export const HAND_DRAGGING = "reader-hand-dragging";
const INTERACTIVE =
  'a[href], button, input, textarea, select, label, summary, [contenteditable]:not([contenteditable="false"]), [role="button"], [role="link"], [draggable="true"], pre, table, img, svg, canvas, video, audio, iframe, object, embed';
const OVERLAY =
  ".context-menu, .context-menu-backdrop, .shortcut-help-overlay, .palette, .highlight-card";
let dispose: (() => void) | null = null;

interface Drag {
  scroller: HTMLElement;
  viewer: Element;
  file: string | null;
  pointerId: number;
  startY: number;
  lastY: number;
  moved: boolean;
}

export function setupReaderHand(): void {
  dispose?.();
  let drag: Drag | null = null;
  let point: { x: number; y: number } | null = null;
  let frame: number | null = null;
  let suppressClickUntil = 0;
  let buttons = 0;
  let modified = false;
  const root = document.documentElement;
  const clearHover = (): void => root.classList.remove(HAND_READY);
  const scrollerAt = (target: Element): HTMLElement | null => {
    if (document.querySelector(OVERLAY) || target.closest(INTERACTIVE)) return null;
    const content = target.closest<HTMLElement>(".main-area.distraction-free .content");
    return content?.querySelector("[data-quietmark-loaded]") ? content : null;
  };
  const updateHover = (target?: Element): void => {
    if (drag || !point) return;
    if (buttons || modified) {
      clearHover();
      return;
    }
    target ??= document.elementFromPoint(point.x, point.y) ?? undefined;
    const content = target ? scrollerAt(target) : null;
    root.classList.toggle(
      HAND_READY,
      !!content && !isTextAtPoint(content, target!, point.x, point.y),
    );
  };
  const validDrag = (): boolean =>
    !!drag &&
    drag.scroller.isConnected &&
    !!drag.scroller.closest(".main-area.distraction-free") &&
    drag.scroller.contains(drag.viewer) &&
    drag.viewer.getAttribute("data-quietmark-loaded") === drag.file &&
    !document.querySelector(OVERLAY);
  const end = (): void => {
    const previous = drag;
    drag = null;
    root.classList.remove(HAND_DRAGGING);
    clearHover();
    if (previous?.scroller.hasPointerCapture?.(previous.pointerId)) {
      previous.scroller.releasePointerCapture(previous.pointerId);
    }
  };
  const move = (event: PointerEvent): void => {
    if (event.pointerType && event.pointerType !== "mouse") return;
    point = { x: event.clientX, y: event.clientY };
    buttons = event.buttons;
    modified = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey;
    if (drag) {
      if (!validDrag() || !(event.buttons & 1)) {
        end();
        return;
      }
      event.preventDefault();
      const delta = drag.lastY - event.clientY;
      drag.lastY = event.clientY;
      drag.moved ||= Math.abs(event.clientY - drag.startY) >= 3;
      const top = Math.max(
        0,
        Math.min(
          drag.scroller.scrollHeight - drag.scroller.clientHeight,
          drag.scroller.scrollTop + delta,
        ),
      );
      drag.scroller.scrollTo({ top, behavior: "instant" });
      return;
    }
    if (event.buttons || event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) {
      clearHover();
      return;
    }
    updateHover(event.target instanceof Element ? event.target : undefined);
  };
  const down = (event: PointerEvent): void => {
    suppressClickUntil = 0;
    buttons = event.buttons;
    modified = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey;
    clearHover();
    if (
      drag ||
      event.button !== 0 ||
      event.isPrimary === false ||
      (event.pointerType && event.pointerType !== "mouse") ||
      event.ctrlKey ||
      event.altKey ||
      event.metaKey ||
      event.shiftKey ||
      !(event.target instanceof Element)
    )
      return;
    point = { x: event.clientX, y: event.clientY };
    const scroller = scrollerAt(event.target);
    if (!scroller || isTextAtPoint(scroller, event.target, event.clientX, event.clientY)) return;
    const viewer = scroller.querySelector("[data-quietmark-loaded]")!;
    event.preventDefault();
    releaseDestination();
    scroller.scrollTo({ top: scroller.scrollTop, behavior: "instant" });
    drag = {
      scroller,
      viewer,
      file: viewer.getAttribute("data-quietmark-loaded"),
      pointerId: event.pointerId,
      startY: event.clientY,
      lastY: event.clientY,
      moved: false,
    };
    clearHover();
    root.classList.add(HAND_DRAGGING);
    scroller.setPointerCapture?.(event.pointerId);
  };
  const up = (event: PointerEvent): void => {
    buttons = event.buttons;
    if (drag) {
      if (event.pointerId !== drag.pointerId) return;
      if (drag.moved) suppressClickUntil = Date.now() + 350;
      end();
    }
    updateHover();
  };
  const cancel = (): void => {
    end();
    point = null;
    buttons = 0;
    modified = false;
  };
  const lostCapture = (event: PointerEvent): void => {
    if (drag?.pointerId === event.pointerId) cancel();
  };
  const click = (event: MouseEvent): void => {
    if (suppressClickUntil > Date.now()) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
    suppressClickUntil = 0;
  };
  const key = (event: KeyboardEvent): void => {
    modified = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey;
    if (event.key === "Escape" && drag) {
      event.preventDefault();
      event.stopImmediatePropagation();
      cancel();
    } else if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) clearHover();
  };
  const refresh = (): void => {
    if (drag && !validDrag()) end();
    if (frame === null)
      frame = requestAnimationFrame(() => {
        frame = null;
        updateHover();
      });
  };
  const keyUp = (event: KeyboardEvent): void => {
    modified = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey;
    refresh();
  };
  const leave = (): void => {
    if (!drag) {
      clearHover();
      point = null;
    }
  };
  const visibility = (): void => {
    if (document.hidden) cancel();
  };
  const observer = new MutationObserver(refresh);
  observer.observe(document.body, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["class", "style", "data-quietmark-loaded"],
  });
  document.addEventListener("pointermove", move, { capture: true, passive: false });
  document.addEventListener("pointerdown", down, { capture: true, passive: false });
  window.addEventListener("pointerup", up, true);
  window.addEventListener("pointercancel", lostCapture, true);
  window.addEventListener("lostpointercapture", lostCapture, true);
  document.addEventListener("click", click, true);
  window.addEventListener("keydown", key, true);
  document.addEventListener("keyup", keyUp, true);
  document.addEventListener("pointerleave", leave);
  document.addEventListener("visibilitychange", visibility);
  document.addEventListener("scroll", refresh, { capture: true, passive: true });
  window.addEventListener("resize", refresh);
  window.addEventListener("blur", cancel);
  dispose = () => {
    observer.disconnect();
    if (frame !== null) cancelAnimationFrame(frame);
    cancel();
    document.removeEventListener("pointermove", move, true);
    document.removeEventListener("pointerdown", down, true);
    window.removeEventListener("pointerup", up, true);
    window.removeEventListener("pointercancel", lostCapture, true);
    window.removeEventListener("lostpointercapture", lostCapture, true);
    document.removeEventListener("click", click, true);
    window.removeEventListener("keydown", key, true);
    document.removeEventListener("keyup", keyUp, true);
    document.removeEventListener("pointerleave", leave);
    document.removeEventListener("visibilitychange", visibility);
    document.removeEventListener("scroll", refresh, true);
    window.removeEventListener("resize", refresh);
    window.removeEventListener("blur", cancel);
  };
}

export function teardownReaderHand(): void {
  dispose?.();
  dispose = null;
}
