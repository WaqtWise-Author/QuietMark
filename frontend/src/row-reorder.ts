/**
 * Dragging one of the kept folders to another place in their list.
 *
 * Followed by the pointer rather than by the browser's own drag and drop: on
 * Windows the window takes every drop itself, to learn the paths of files
 * dropped on it, and the page is never told what is being dragged over it.
 */

/** Names a row that can be moved. */
const ROW = "[data-reorder-row]";

/** How far the pointer goes before a press is a drag and not a click. */
const THRESHOLD = 6;

/** How near the end of the list a drag scrolls it, and by how much. */
const EDGE = 28;
const EDGE_STEP = 14;

/** Row `from` was let go beside row `to`: after it, or before it. */
export interface RowMove {
  from: number;
  to: number;
  after: boolean;
}

/**
 * Where a row dragged from `from` lands with the pointer at `y`, or null when
 * that is where it already is. `rows` are the rows' boxes in list order.
 */
export function rowMove(
  rows: readonly { top: number; height: number }[],
  from: number,
  y: number,
): RowMove | null {
  // The gap the pointer is nearest: gap `n` is the one above row `n`.
  const gap = rows.filter((row) => row.top + row.height / 2 < y).length;
  if (gap === from || gap === from + 1) {
    return null;
  }
  // Named by the row below it, since what a row has open is drawn between it
  // and the next one.
  return gap < rows.length
    ? { from, to: gap, after: false }
    : { from, to: rows.length - 1, after: true };
}

interface Drag {
  row: HTMLElement;
  pointerId: number;
  startX: number;
  startY: number;
  count: number;
  moving: boolean;
}

let drag: Drag | null = null;
let onDrop: ((move: RowMove) => void) | null = null;

/** Register what a finished drag is handed to; the last one asked wins. */
export function onMove(callback: (move: RowMove) => void): void {
  onDrop = callback;
}

function rows(): HTMLElement[] {
  return [...document.querySelectorAll<HTMLElement>(ROW)];
}

function target(y: number): RowMove | null {
  const all = rows();
  const from = drag ? all.indexOf(drag.row) : -1;
  // A list that changed under the pointer no longer means what was picked up.
  if (!drag || from < 0 || all.length !== drag.count) {
    return null;
  }
  return rowMove(
    all.map((row) => row.getBoundingClientRect()),
    from,
    y,
  );
}

function clearMarks(): void {
  for (const row of rows()) {
    row.classList.remove("left-sidebar-drop-before", "left-sidebar-drop-after");
  }
}

function end(): void {
  if (drag?.moving) {
    clearMarks();
    drag.row.classList.remove("dragging");
    document.body.classList.remove("row-dragging");
    if (drag.row.hasPointerCapture?.(drag.pointerId)) {
      drag.row.releasePointerCapture(drag.pointerId);
    }
  }
  drag = null;
}

function scrollAtEdge(y: number): void {
  const list = drag?.row.closest<HTMLElement>(".left-sidebar-explorer");
  if (!list) {
    return;
  }
  const { top, bottom } = list.getBoundingClientRect();
  if (y < top + EDGE) {
    list.scrollTop -= EDGE_STEP;
  } else if (y > bottom - EDGE) {
    list.scrollTop += EDGE_STEP;
  }
}

function down(event: PointerEvent): void {
  end();
  if (event.button !== 0 || !(event.target instanceof Element)) {
    return;
  }
  const row = event.target.closest<HTMLElement>(ROW);
  if (!row || event.target.closest("button")) {
    return;
  }
  drag = {
    row,
    pointerId: event.pointerId,
    startX: event.clientX,
    startY: event.clientY,
    count: rows().length,
    moving: false,
  };
}

function move(event: PointerEvent): void {
  if (!drag || event.pointerId !== drag.pointerId) {
    return;
  }
  // Let go somewhere the page did not hear of it.
  if ((event.buttons & 1) === 0) {
    end();
    return;
  }
  if (!drag.moving) {
    if (Math.hypot(event.clientX - drag.startX, event.clientY - drag.startY) < THRESHOLD) {
      return;
    }
    drag.moving = true;
    drag.row.setPointerCapture?.(drag.pointerId);
    drag.row.classList.add("dragging");
    document.body.classList.add("row-dragging");
  }
  scrollAtEdge(event.clientY);
  clearMarks();
  const landing = target(event.clientY);
  if (landing) {
    rows()[landing.to].classList.add(
      landing.after ? "left-sidebar-drop-after" : "left-sidebar-drop-before",
    );
  }
}

/** The click a drag ends in is not one: it would open or fold the folder. */
function swallowClick(): void {
  const swallow = (event: MouseEvent): void => {
    event.preventDefault();
    event.stopImmediatePropagation();
  };
  document.addEventListener("click", swallow, { capture: true, once: true });
  setTimeout(() => document.removeEventListener("click", swallow, true), 0);
}

function up(event: PointerEvent): void {
  if (!drag || event.pointerId !== drag.pointerId) {
    return;
  }
  if (!drag.moving) {
    end();
    return;
  }
  const landing = target(event.clientY);
  end();
  swallowClick();
  if (landing) {
    onDrop?.(landing);
  }
}

function key(event: KeyboardEvent): void {
  if (event.key === "Escape" && drag?.moving) {
    event.preventDefault();
    event.stopImmediatePropagation();
    end();
    // The button is still down, and letting go of it is not a click either.
    document.addEventListener("pointerup", swallowClick, { capture: true, once: true });
  }
}

export function setup(): void {
  document.addEventListener("pointerdown", down, true);
  document.addEventListener("pointermove", move, true);
  document.addEventListener("pointerup", up, true);
  document.addEventListener("pointercancel", end, true);
  window.addEventListener("blur", end);
  window.addEventListener("keydown", key, true);
}
