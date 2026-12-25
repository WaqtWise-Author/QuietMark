/**
 * The element of the document that carries `id`.
 *
 * Looked for inside the document alone: the app around it has elements with
 * ids of their own, and a heading may well be called the same ("Main").
 */
export function pageTarget(
  id: string,
  body: ParentNode | null = document.querySelector(".markdown-body"),
): HTMLElement | null {
  if (!id || !body) return null;
  // Asked for every heading as the page scrolls, so the quick way comes first.
  const first = document.getElementById(id);
  if (first && body.contains(first)) return first;
  return body.querySelector<HTMLElement>(`[id="${CSS.escape(id)}"]`);
}
