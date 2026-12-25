/// The block a right click landed on.
///
/// Marked on the page while the context menu is open, so the reader sees what
/// the menu is about.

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
