/** Test actual rendered text rectangles, rather than a paragraph's padded box. */
function containsPoint(rects: Iterable<DOMRect>, x: number, y: number): boolean {
  for (const rect of rects) {
    if (
      rect.width > 0 &&
      rect.height > 0 &&
      x >= rect.left &&
      x < rect.right &&
      y >= rect.top &&
      y < rect.bottom
    )
      return true;
  }
  return false;
}

export function isTextAtPoint(
  container: HTMLElement,
  target: Element,
  x: number,
  y: number,
): boolean {
  type CaretDocument = Document & {
    caretPositionFromPoint?: (x: number, y: number) => { offsetNode: Node } | null;
  };
  const doc = document as CaretDocument;
  let node: Node | null = null;
  if (typeof doc.caretPositionFromPoint === "function") {
    node = doc.caretPositionFromPoint(x, y)?.offsetNode ?? null;
  } else if (typeof doc.caretRangeFromPoint === "function") {
    node = doc.caretRangeFromPoint(x, y)?.startContainer ?? null;
  }
  if (node?.nodeType === Node.TEXT_NODE && container.contains(node)) {
    const range = document.createRange();
    range.selectNodeContents(node);
    return containsPoint(range.getClientRects(), x, y);
  }

  // Conservative fallback for hosts without caret hit-testing. Limit traversal
  // and keep selection available if a large subtree cannot be measured cheaply.
  const walker = document.createTreeWalker(target, NodeFilter.SHOW_TEXT);
  let count = 0;
  while ((node = walker.nextNode())) {
    if (++count > 256) return true;
    if (!node.textContent?.trim()) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    if (containsPoint(range.getClientRects(), x, y)) return true;
  }
  return false;
}
