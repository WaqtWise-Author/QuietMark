/// The block a right click landed on.
///
/// Marked on the page while the context menu is open, and kept so that the
/// menu's items can ask what it holds: an image's file, a link's address.
/// It lives in JS because it is a DOM element, which goes when another
/// document is drawn.

const CURSOR_CLASS = "content-cursor-active";

const BLOCK_SELECTOR = [
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "p",
  "pre",
  "table",
  "blockquote",
  "ul",
  "ol",
  "img:not(a img)",
  "div.preprocessed-math-display",
].join(", ");

let current: Element | null = null;

function blocks(): Element[] {
  const body = document.querySelector(".markdown-body");
  if (!body) return [];
  return Array.from(body.querySelectorAll(BLOCK_SELECTOR)).filter((el) => {
    // Skip elements nested inside rendered special blocks (keep the block itself)
    const mermaid = el.closest("pre.preprocessed-mermaid");
    if (mermaid && mermaid !== el) return false;
    const math = el.closest("div.preprocessed-math-display");
    if (math && math !== el) return false;

    // Skip empty elements (images are valid without text content)
    return el.tagName === "IMG" || Boolean(el.textContent?.trim());
  });
}

export function setFromContextTarget(target: Element): void {
  if (!(target instanceof Element)) return;
  const block = blocks().find((el) => el.contains(target));
  if (!block) return;
  clearCursor();
  current = block;
  block.classList.add(CURSOR_CLASS);
}

export function clearCursor(): void {
  current?.classList.remove(CURSOR_CLASS);
  current = null;
}

/** Put it away once the menu item just picked has had its answer. */
export function clearCursorDeferred(): void {
  setTimeout(clearCursor, 0);
}

export function getCurrentElement(): Element | null {
  return current && document.contains(current) ? current : null;
}

/**
 * The image under the cursor, as the candidate the browser actually picked:
 * inside a `<picture>` or with a `srcset`, `src` holds the fallback rather
 * than the variant on screen. `currentSrc` is empty until the image loads,
 * hence the fallback.
 */
export function getImageSrc(): string {
  const el = getCurrentElement();
  if (!el || el.tagName !== "IMG") return "";
  const img = el as HTMLImageElement;
  return img.currentSrc || img.src;
}

/**
 * The link under the cursor as written in the document: the href of an
 * anchor, or the `data-md-link` of a document link (rendered as
 * `span.md-link`, fragment included).
 */
export function getLinkHref(): string {
  const el = getCurrentElement();
  if (!el) return "";
  const selector = "a[href], span.md-link[data-md-link]";
  const link = el.closest(selector) ?? el.querySelector(selector);
  if (link instanceof HTMLAnchorElement) return link.getAttribute("href") ?? "";
  if (link instanceof HTMLElement) return link.dataset.mdLink ?? "";
  return "";
}
