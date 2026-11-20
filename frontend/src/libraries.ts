/** Rendering-library slots installed once by the desktop entry point. */

/** Pele, which draws Mermaid's syntax; a renderer needs nothing of it but `render`. */
export type MermaidLibrary = Pick<typeof import("pele"), "render">;
export type KatexLibrary = typeof import("katex").default;
export type Html2CanvasLibrary = typeof import("html2canvas").default;
export type HljsLibrary = typeof import("highlight.js").default;

let mermaid: MermaidLibrary | null = null;
let katex: KatexLibrary | null = null;
let html2canvas: Html2CanvasLibrary | null = null;
let hljs: HljsLibrary | null = null;

export function provideMermaid(library: MermaidLibrary): void {
  mermaid = library;
}

export function mermaidLibrary(): MermaidLibrary | null {
  return mermaid;
}

export function provideKatex(library: KatexLibrary): void {
  katex = library;
}

export function katexLibrary(): KatexLibrary | null {
  return katex;
}

export function provideHtml2Canvas(library: Html2CanvasLibrary): void {
  html2canvas = library;
}

export function html2canvasLibrary(): Html2CanvasLibrary | null {
  return html2canvas;
}

/** Install the full language set used by the desktop reader. */
export function provideHljs(library: HljsLibrary): void {
  hljs = library;
}

export function hljsLibrary(): HljsLibrary | null {
  return hljs;
}
