import "../style/main.css";

import { createQuietMarkApi } from "./api";
import { refreshReadingPosition, setupReadingPosition } from "./reading-position";
import { setupRowHover } from "./row-hover";
import { setupScrollbarReach } from "./scrollbar-reach";
import { currentTheme } from "./theme";
import { setCurrentTheme } from "./theme-switch";
import { renderCoordinator } from "./render-coordinator";
import { FRAME_SELECTOR } from "./html-embed-renderer";
import * as keyboardInterceptor from "./keyboard-interceptor";
import * as mouseNavigation from "./mouse-navigation";
import * as contentCursor from "./content-cursor";
import * as linkPreview from "./link-preview";
import * as fragmentLink from "./fragment-link";
import * as stickyTableHead from "./sticky-table-head";
import * as videoFallback from "./video-fallback";

export { setCurrentTheme } from "./theme-switch";

export function init(): void {
  renderCoordinator.init();
  renderCoordinator.ignoreWithin(FRAME_SELECTOR);

  // The header's line and the gutter's current tick both answer to where the
  // reader is, and a new document moves them without a scroll happening. The
  // callback fires once, so it re-arms itself for the render after this one.
  setupReadingPosition();
  // The full name of a row the panel had to cut, floating clear of the box
  // that scrolls it.
  setupRowHover();
  // What a footnote, a heading link or a document link points at, on a
  // rest over the link.
  linkPreview.setup();
  // A link to elsewhere on the page — a footnote and the way back from it.
  fragmentLink.setup();
  // The scrollbar, brought up to a native width by the pointer arriving at
  // the edge it is on.
  setupScrollbarReach();
  // A long table's header row, held at the top of the view while it is read.
  stickyTableHead.setup();
  // A GitHub video that cannot play, swapped for the link it holds.
  videoFallback.setup();
  // Keep reading position in sync when the keyboard content cursor moves.
  contentCursor.onCursorChange(refreshReadingPosition);
  const trackAfterRender = (): void => {
    refreshReadingPosition();
    // A document replaced under a preview takes the preview's link with it.
    linkPreview.hideIfDetached();
    renderCoordinator.onRenderComplete(trackAfterRender);
  };
  renderCoordinator.onRenderComplete(trackAfterRender);

  // Expose QuietMark API on window for Rust interop
  window.QuietMark = createQuietMarkApi();

  // Set up keyboard interceptor event listeners
  keyboardInterceptor.setup();

  // The mouse's thumb buttons, which walk the history like the arrows do.
  mouseNavigation.setup();

  // Listen for theme changes from Rust
  document.addEventListener("quietmark:theme-changed", ((event: CustomEvent) => {
    setCurrentTheme(event.detail);
  }) as EventListener);

  // Set initial theme
  setCurrentTheme(currentTheme());
}

// The host may inject test or alternate libraries; normal use loads them lazily.
export { provideMermaid, provideKatex, provideHtml2Canvas, provideHljs } from "./libraries";
