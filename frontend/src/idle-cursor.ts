/** Idle pointer hiding for the desktop reader; exported pages never opt in. */
export const HIDDEN_CURSOR_CLASS = "idle-cursor-hidden";
const DELAY_ATTRIBUTE = "data-cursor-hide-delay-ms";

let dispose: (() => void) | null = null;

export function setupIdleCursor(): void {
  dispose?.();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let delay = 0;
  let suspended = false;
  let pressed = false;
  let lastPoint: string | null = null;

  const reveal = (): void => {
    clearTimeout(timer);
    timer = undefined;
    document.documentElement.classList.remove(HIDDEN_CURSOR_CLASS);
  };
  const blocked = (): boolean =>
    suspended ||
    pressed ||
    document.hidden ||
    // Keep menus, text selections and embedded interactive documents usable.
    !!document.querySelector(
      ".context-menu, .context-menu-backdrop, .shortcut-help-overlay, iframe:hover",
    );
  const restart = (): void => {
    reveal();
    if (delay > 0 && !blocked()) {
      timer = setTimeout(() => {
        if (!blocked()) document.documentElement.classList.add(HIDDEN_CURSOR_CLASS);
      }, delay);
    }
  };
  const readDelay = (): number => {
    const app = document.querySelector<HTMLElement>(`.app-container[${DELAY_ATTRIBUTE}]`);
    const value = Number(app?.getAttribute(DELAY_ATTRIBUTE));
    return app?.classList.contains("distraction-free") && Number.isFinite(value) && value > 0
      ? Math.min(10000, Math.max(1000, value))
      : 0;
  };
  const sync = (): void => {
    const next = readDelay();
    if (next !== delay) {
      delay = next;
      restart();
    } else if (blocked()) {
      reveal();
    } else if (delay > 0 && timer === undefined) {
      restart();
    }
  };
  const move = (event: PointerEvent): void => {
    if (event.pointerType && event.pointerType !== "mouse") return;
    const point = `${event.clientX},${event.clientY}`;
    if (point === lastPoint) return;
    lastPoint = point;
    suspended = false;
    restart();
  };
  const down = (): void => {
    pressed = true;
    reveal();
  };
  const up = (): void => {
    pressed = false;
    restart();
  };
  const pause = (): void => {
    suspended = true;
    pressed = false;
    reveal();
  };
  const resume = (): void => {
    suspended = false;
    lastPoint = null;
    restart();
  };
  const visibility = (): void => (document.hidden ? pause() : resume());
  // Attributes are updated by Rust on entry/exit and when live settings change.
  const observer = new MutationObserver(sync);
  observer.observe(document.body, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: [DELAY_ATTRIBUTE, "class"],
  });
  document.addEventListener("pointermove", move, true);
  document.addEventListener("pointerdown", down, true);
  window.addEventListener("pointerup", up, true);
  window.addEventListener("pointercancel", up, true);
  window.addEventListener("lostpointercapture", up, true);
  document.addEventListener("pointerleave", pause);
  document.addEventListener("pointerenter", resume);
  document.addEventListener("visibilitychange", visibility);
  window.addEventListener("blur", pause);
  window.addEventListener("focus", resume);
  sync();
  dispose = () => {
    observer.disconnect();
    reveal();
    document.removeEventListener("pointermove", move, true);
    document.removeEventListener("pointerdown", down, true);
    window.removeEventListener("pointerup", up, true);
    window.removeEventListener("pointercancel", up, true);
    window.removeEventListener("lostpointercapture", up, true);
    document.removeEventListener("pointerleave", pause);
    document.removeEventListener("pointerenter", resume);
    document.removeEventListener("visibilitychange", visibility);
    window.removeEventListener("blur", pause);
    window.removeEventListener("focus", resume);
  };
}

export function teardownIdleCursor(): void {
  dispose?.();
  dispose = null;
}
