/**
 * Where the reader is in the document, for the chrome that answers to it: the
 * contents gutter's current tick, the marks a search left on it, and the
 * margin trace's place beside the page.
 *
 * All of it is the same question asked in different words — where in this
 * document are we, and what is around us — so it shares one passive scroll
 * listener and one frame's worth of work. The scrollbar the reader sees is
 * the same question again, so it is drawn from here too.
 */

import { pageTarget } from "./page-target";
import { releaseDestination } from "./scroll-destination";
import { drawScrollIndicator } from "./scroll-indicator";

/**
 * How much of the column a marginal one has to centre itself against.
 *
 * Both are set level with the middle of what is being read, and what is being
 * read is the document — until the document is taller than the window, when
 * it is the window. So: the smaller of the two.
 */
const MARGIN_EXTENT = "--margin-extent";

/**
 * How far the margin trace has to move to reach the document.
 *
 * The trace is laid out at the left edge of the content area, but the column
 * it annotates is centred in what is left of the window, so at a wide window
 * the two are half a screen apart. This closes that: the names sit in the
 * document's own margin, which is the only place a marginal note means
 * anything.
 */
const TRACE_OFFSET = "--trace-offset";

/**
 * How much air is left between the margin trace and the text it is about.
 *
 * Kept here rather than as padding on the column, so that widening the gap
 * moves the whole column instead of eating the room its names are set in.
 */
export const MARGIN_GAP = 56;

/** The attribute that says the page has taken the margin the trace sits in. */
const TRACE_CROWDED = "data-trace-crowded";

/** The attribute that says the trace has been moved to where it belongs. */
const TRACE_READY = "data-trace-ready";

/** The same as [`TRACE_CROWDED`], for the margin the contents line stands in. */
const GUTTER_CROWDED = "data-gutter-crowded";

/** The attribute that says the page is keeping the line's column back. */
const RULER = "data-ruler";

/** How far down the contents line is filled: to the dot of the section read. */
const LINE_FILL = "--line-fill";

/**
 * Where the margin trace goes, and whether there is a margin left to put it
 * in.
 *
 * `room` is the distance between the column where it is laid out — at the
 * left edge of the reading area — and the page. The column is moved that far,
 * less the gap it keeps from the text.
 *
 * The layout budget reserves each column's width against the document's
 * *minimum* width, but the page is set to its own width and centred in
 * whatever is left of the window — so magnifying the page, or a wide panel
 * beside it, closes the margin while the budget still allows the column. When
 * the margin can no longer hold it at its distance from the text, the column
 * gives way, as it does to every other claim on the space; the alternative is
 * a column written over the first inch of every line.
 */
export function marginColumn(room: number): { offset: number; crowded: boolean } {
  if (room < MARGIN_GAP) {
    return { offset: 0, crowded: true };
  }
  return { offset: Math.round(room - MARGIN_GAP), crowded: false };
}

/** The attribute that marks the heading the reader is inside. */
const CURRENT = "data-current";

/** The attribute that marks a heading a search has hits under. */
const HIT = "data-hit";

/** The ink a hit is drawn in, by the colour name the mark carries. */
const HIT_COLOURS: Record<string, string> = {
  green: "var(--mark-green)",
  blue: "var(--mark-blue)",
  pink: "var(--mark-pink)",
  orange: "var(--mark-orange)",
  purple: "var(--mark-purple)",
};

/**
 * Which marks fall under each heading.
 *
 * The contents are the one place that can say *where* in the document a search
 * found something, and the ticks are already a map of the document — so the
 * hits are marked on them. Walking the body once in document order is what
 * attributes a hit to a heading: the last heading passed is the one it is in.
 *
 * A highlight the reader made is a mark like a pinned one, in its own colour.
 *
 * Every colour under a heading, not the first: a section that holds two marks
 * is a different answer from one that holds either of them, and the reader
 * asked the question by keeping both.
 */
export function hitsByHeading(
  body: HTMLElement,
  visibleIds?: ReadonlySet<string>,
): Map<string, string[]> {
  const hits = new Map<string, string[]>();
  // This runs as the page scrolls. With nothing marked there is nothing to
  // attribute, and a long document is not walked through to find that out.
  if (!body.querySelector(".pinned-highlight, .user-highlight, .search-highlight")) {
    return hits;
  }
  let heading: string | null = null;

  const walker = document.createTreeWalker(body, NodeFilter.SHOW_ELEMENT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    if (!(node instanceof HTMLElement)) {
      continue;
    }
    if (/^H[1-6]$/.test(node.tagName) && node.id) {
      // Hidden descendants inherit the last displayed section. Before the
      // first displayed heading, there is no section to attribute them to.
      if (!visibleIds || visibleIds.has(node.id)) {
        heading = node.id;
      }
      continue;
    }
    const coloured =
      node.classList.contains("pinned-highlight") || node.classList.contains("user-highlight");
    if (!coloured && !node.classList.contains("search-highlight")) {
      continue;
    }
    if (heading === null) {
      continue;
    }
    const name = coloured ? node.dataset.color : undefined;
    const colour = (name && HIT_COLOURS[name]) || "var(--data-lemon-color-emphasis)";
    const found = hits.get(heading);
    if (!found) {
      hits.set(heading, [colour]);
    } else if (!found.includes(colour)) {
      found.push(colour);
    }
  }

  return hits;
}

/**
 * Set an attribute, or take it away, if that changes anything.
 *
 * An attribute set to what it already says still counts as a change to
 * whoever watches the page. The renderer does, and it asks for all of this
 * again after every pass, so the two would go round for as long as the
 * document is open.
 */
function setMark(element: HTMLElement, name: string, value: string | null): void {
  if (element.getAttribute(name) === value) {
    return;
  }
  if (value === null) {
    element.removeAttribute(name);
  } else {
    element.setAttribute(name, value);
  }
}

/** The same for a custom property. */
function setVariable(element: HTMLElement, name: string, value: string | null): void {
  if (element.style.getPropertyValue(name) === (value ?? "")) {
    return;
  }
  if (value === null) {
    element.style.removeProperty(name);
  } else {
    element.style.setProperty(name, value);
  }
}

function drawHits(row: HTMLElement, colours: string[]): void {
  const box = row.querySelector<HTMLElement>(".contents-toc-hits");
  if (!box) {
    return;
  }
  const drawn = Array.from(box.children).map((dot) =>
    dot instanceof HTMLElement ? dot.style.background : "",
  );
  if (drawn.length === colours.length && drawn.every((c, i) => c === colours[i])) {
    return;
  }
  box.replaceChildren(
    ...colours.map((colour) => {
      const dot = document.createElement("i");
      dot.style.background = colour;
      return dot;
    }),
  );
}

/**
 * How far past the top of the reading area a heading counts as behind us.
 *
 * A heading sitting exactly on the fold is the one being read, not the one
 * before it, and a rounding error either way should not flicker the tick.
 */
const HEADING_MARGIN = 4;

/**
 * Which heading the reader is inside, as an index into `offsets`: how far down
 * the document each heading is, in document order. `-1` with no headings.
 *
 * That is the last heading to have passed the top of the view. The headings of
 * the last screen never get there, though: the document stops scrolling first.
 * Left to the rule they would never be the one being read, and the line would
 * stand still at an earlier section with the end of the document on screen. So
 * the scrolling that is left once the last heading that can reach the top has
 * reached it is shared out among them, in the order and in the proportion they
 * are written, and the end of the document is the last one's.
 */
export function headingAt(
  offsets: readonly number[],
  scrollTop: number,
  maxScroll: number,
): number {
  if (offsets.length === 0) {
    return -1;
  }
  const line = scrollTop + HEADING_MARGIN;
  // Above the first heading there is no heading to be inside, so the first
  // one stands in: the reader is in the document it opens.
  let reachable = 0;
  offsets.forEach((offset, index) => {
    if (offset <= maxScroll + HEADING_MARGIN) {
      reachable = index;
    }
  });
  let current = 0;
  for (let index = 0; index <= reachable; index += 1) {
    if (offsets[index] <= line) {
      current = index;
    }
  }
  // A document that does not scroll says nothing by where it is.
  if (current < reachable || maxScroll <= 0) {
    return current;
  }
  const start = Math.min(offsets[reachable], maxScroll);
  const span = offsets[offsets.length - 1] - start;
  for (let index = reachable + 1; index < offsets.length; index += 1) {
    const share = (offsets[index] - start) / span;
    if (start + share * (maxScroll - start) <= line) {
      current = index;
    }
  }
  return current;
}

/**
 * The heading the reader asked to be taken to, for as long as they are there.
 *
 * Several headings of the last screen are all reached by scrolling to the same
 * place, the end, so where the view stands cannot say which of them was asked
 * for. What was asked for does.
 */
let chosen: { id: string; arrived: boolean } | null = null;

/** Mark `id` as the section being read once the view is where it leads. */
export function chooseHeading(id: string): void {
  chosen = { id, arrived: false };
  refreshReadingPosition();
}

/** The chosen heading, if the view is standing where going to it ends. */
function chosenHeading(
  headings: readonly { id: string; offset: number }[],
  scrollTop: number,
  maxScroll: number,
): string | null {
  const target = chosen && headings.find(({ id }) => id === chosen?.id);
  if (!chosen || !target) {
    return null;
  }
  const there = Math.abs(scrollTop - Math.min(target.offset, maxScroll)) <= HEADING_MARGIN;
  if (there) {
    chosen.arrived = true;
    return target.id;
  }
  if (chosen.arrived) {
    chosen = null;
  }
  return null;
}

let scheduled = false;

/**
 * The scroller the listener is on.
 *
 * Dioxus can replace the element, and it does not exist at all in a page
 * `quietmark page` wrote, so the listener is attached where the element is found
 * rather than once at startup.
 */
let listening: HTMLElement | null = null;

function scroller(): HTMLElement | null {
  return document.querySelector(".content");
}

/**
 * The page whose height everything here is measured against.
 *
 * It does not arrive at its full height: code blocks are highlighted,
 * diagrams and formulae are drawn, images load, and each of those makes the
 * page taller after it was last measured. A scroll does not necessarily
 * follow — the reader may still be looking at the first screen — so nothing
 * else would ask for the measurement again, and the trace would sit level
 * with the middle of a document that no longer exists.
 */
let measured: HTMLElement | null = null;

/**
 * The reading area the page is centred in.
 *
 * What the trace is placed against is the margin between the two, and the
 * area is the side of it that the panel moves: widening a pinned panel takes
 * the margin without touching the page, which keeps its own width and simply
 * has less room to be centred in.
 */
let framed: HTMLElement | null = null;
let growth: ResizeObserver | null = null;

/** Move the one observation kept in a slot from `current` to `next`. */
function watch(current: HTMLElement | null, next: HTMLElement | null): HTMLElement | null {
  if (current === next) {
    return current;
  }
  growth ??= new ResizeObserver(() => refreshReadingPosition());
  if (current) {
    growth.unobserve(current);
  }
  if (next) {
    growth.observe(next);
  }
  return next;
}

function update(): void {
  scheduled = false;

  const content = scroller();
  if (!content) {
    return;
  }
  if (listening !== content) {
    listening?.removeEventListener("scroll", refreshReadingPosition);
    content.addEventListener("scroll", refreshReadingPosition, { passive: true });
    listening = content;
  }

  const indicator = document.querySelector<HTMLElement>(".scroll-indicator");
  if (indicator) {
    drawScrollIndicator(indicator, content);
  }

  const area = content.closest<HTMLElement>(".content-area");
  const body = content.querySelector<HTMLElement>(".markdown-body");
  measured = watch(measured, body);
  framed = watch(framed, content);
  if (area) {
    const document_ = body?.getBoundingClientRect().height ?? content.clientHeight;
    const window_ = content.clientHeight;
    setVariable(area, MARGIN_EXTENT, `${Math.round(Math.min(document_, window_))}px`);

    // Layout coordinates for the columns, so that the offset already applied
    // to one does not feed back into the next measurement. The page is
    // measured where it is painted, because zoom is what closes these
    // margins: the page is magnified, the columns beside it are not.
    // `offsetLeft` reads the same space, both columns being outside the
    // zoomed wrapper.
    const page = body?.getBoundingClientRect();
    const areaLeft = area.getBoundingClientRect().left;

    const trace = area.querySelector<HTMLElement>(".margin-trace");
    if (trace && page) {
      const traceRight = trace.offsetLeft + trace.offsetWidth;
      const { offset, crowded } = marginColumn(page.left - areaLeft - traceRight);
      setVariable(area, TRACE_OFFSET, `${offset}px`);
      area.toggleAttribute(TRACE_CROWDED, crowded);
      // Until this has run once, the column is still at the window's edge
      // rather than beside the text; drawn there and then moved, it reads as
      // the page settling into place after the reader is already looking.
      setMark(area, TRACE_READY, "");
    }

    const gutter = area.querySelector<HTMLElement>(".contents-gutter");
    // Whether the page keeps the line's column back. Answered by looking for
    // the line rather than by asking whether the width allows one: a document
    // with no headings and nothing pinned has no map to draw, and the page
    // would have given up the column to nothing.
    area.toggleAttribute(RULER, gutter !== null);
    // It stands at the reading area's own right edge and does not move, so
    // the only question is whether the page has come under it.
    const covered =
      gutter !== null && page !== undefined && page.right - areaLeft > gutter.offsetLeft;
    area.toggleAttribute(GUTTER_CROWDED, covered);
  }

  // The ticks and the names they stand for are two views of one list, so the
  // current heading is marked on both.
  const marks = document.querySelectorAll<HTMLElement>(
    ".contents-gutter-tick[data-heading], .contents-toc-row[data-heading]",
  );
  if (marks.length === 0) {
    return;
  }

  // The ticks and the rows name the same headings, so each is measured once.
  const top = content.getBoundingClientRect().top + content.clientTop - content.scrollTop;
  const measuredIds = new Set<string>();
  const headings: { id: string; offset: number }[] = [];
  for (const mark of marks) {
    const id = mark.dataset.heading;
    const heading = id && !measuredIds.has(id) ? pageTarget(id) : null;
    if (!id || !heading) {
      continue;
    }
    measuredIds.add(id);
    headings.push({ id, offset: heading.getBoundingClientRect().top - top });
  }
  const maxScroll = content.scrollHeight - content.clientHeight;
  const currentId =
    chosenHeading(headings, content.scrollTop, maxScroll) ??
    headings[
      headingAt(
        headings.map(({ offset }) => offset),
        content.scrollTop,
        maxScroll,
      )
    ]?.id;

  const visibleIds = area?.querySelector(".contents-toc[data-filtered-headings]")
    ? new Set(Array.from(marks, (mark) => mark.dataset.heading ?? ""))
    : undefined;
  const hits = body ? hitsByHeading(body, visibleIds) : new Map<string, string[]>();

  for (const mark of marks) {
    if (mark.dataset.heading === currentId) {
      setMark(mark, CURRENT, "");
      if (mark.classList.contains("contents-gutter-tick")) {
        const line = mark.parentElement;
        if (line) {
          setVariable(line, LINE_FILL, `${mark.offsetTop + mark.offsetHeight / 2}px`);
        }
      }
    } else {
      setMark(mark, CURRENT, null);
    }

    const hit = (mark.dataset.heading ? hits.get(mark.dataset.heading) : undefined) ?? [];
    const row = mark.classList.contains("contents-toc-row");
    // The ruler answers "is there something here", which one colour says as
    // well as five; the list beside it is where they are told apart.
    setMark(mark, HIT, hit.length > 0 ? "" : null);
    setVariable(mark, "--hit-colour", hit[0] ?? null);
    if (row) {
      drawHits(mark, hit);
    }
  }
}

/** Recompute on the next frame; several calls in one frame cost one pass. */
export function refreshReadingPosition(): void {
  if (scheduled) {
    return;
  }
  scheduled = true;
  requestAnimationFrame(update);
}

/**
 * The contents line stands over the page's margin rather than in the page, so
 * a wheel turned over it would scroll nothing. It scrolls the document.
 */
function scrollThroughLine(event: WheelEvent): void {
  if (event.ctrlKey || !(event.target instanceof Element)) return;
  if (event.target.closest(".contents-gutter")) {
    // The wheel is not over the document, which is where a journey under way
    // listens for the reader taking over.
    releaseDestination();
    scroller()?.scrollBy({ top: event.deltaY });
  }
}

/** A journey the reader takes over is not on its way to a heading any more. */
function abandonChoice(): void {
  if (chosen && !chosen.arrived) {
    chosen = null;
  }
}

export function setupReadingPosition(): void {
  document.addEventListener("wheel", abandonChoice, { capture: true, passive: true });
  document.addEventListener("touchstart", abandonChoice, { capture: true, passive: true });
  document.addEventListener("wheel", scrollThroughLine, { passive: true });
  window.addEventListener("resize", refreshReadingPosition, { passive: true });
  refreshReadingPosition();
}
