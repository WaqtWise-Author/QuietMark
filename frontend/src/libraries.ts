/** Rendering-library slots and lazy loaders shared by the reader and viewer windows. */

/** Pele, which draws Mermaid's syntax; a renderer needs nothing of it but `render`. */
export type MermaidLibrary = Pick<typeof import("pele"), "render">;
export type KatexLibrary = typeof import("katex").default;
export type Html2CanvasLibrary = typeof import("html2canvas").default;
export type HljsLibrary = typeof import("highlight.js").default;

let mermaid: MermaidLibrary | null = null;
let katex: KatexLibrary | null = null;
let html2canvas: Html2CanvasLibrary | null = null;
let hljs: HljsLibrary | null = null;

let mermaidLoad: Promise<MermaidLibrary> | null = null;
let katexLoad: Promise<KatexLibrary> | null = null;
let html2canvasLoad: Promise<Html2CanvasLibrary> | null = null;
let hljsLoad: Promise<HljsLibrary> | null = null;

export function provideMermaid(library: MermaidLibrary): void {
  mermaid = library;
  mermaidLoad = Promise.resolve(library);
}

export function mermaidLibrary(): MermaidLibrary | null {
  return mermaid;
}

/** Load Mermaid only for documents or windows that actually contain diagrams. */
export function loadMermaid(): Promise<MermaidLibrary> {
  if (mermaid) return Promise.resolve(mermaid);
  return (mermaidLoad ??= import("pele")
    .then((library) => {
      mermaid = library;
      return library;
    })
    .catch((error: unknown) => {
      mermaidLoad = null;
      throw error;
    }));
}

export function provideKatex(library: KatexLibrary): void {
  katex = library;
  katexLoad = Promise.resolve(library);
}

export function katexLibrary(): KatexLibrary | null {
  return katex;
}

/** Load KaTeX only for documents or windows that actually contain formulas. */
export function loadKatex(): Promise<KatexLibrary> {
  if (katex) return Promise.resolve(katex);
  return (katexLoad ??= import("katex")
    .then(({ default: library }) => {
      katex = library;
      return library;
    })
    .catch((error: unknown) => {
      katexLoad = null;
      throw error;
    }));
}

export function provideHtml2Canvas(library: Html2CanvasLibrary): void {
  html2canvas = library;
  html2canvasLoad = Promise.resolve(library);
}

/** Load the comparatively expensive DOM rasterizer only for capture/copy actions. */
export function loadHtml2Canvas(): Promise<Html2CanvasLibrary> {
  if (html2canvas) return Promise.resolve(html2canvas);
  return (html2canvasLoad ??= import("html2canvas")
    .then(({ default: library }) => {
      html2canvas = library;
      return library;
    })
    .catch((error: unknown) => {
      html2canvasLoad = null;
      throw error;
    }));
}

/** Install the full language set used by the desktop reader. */
export function provideHljs(library: HljsLibrary): void {
  hljs = library;
  hljsLoad = Promise.resolve(library);
}

/** Load the language highlighter only when a visible code block needs it. */
export function loadHljs(): Promise<HljsLibrary> {
  if (hljs) return Promise.resolve(hljs);
  return (hljsLoad ??= import("highlight.js")
    .then(({ default: library }) => {
      hljs = library;
      return library;
    })
    .catch((error: unknown) => {
      hljsLoad = null;
      throw error;
    }));
}
