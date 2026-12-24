/** The app entry point; rendering libraries are loaded by the feature that needs them. */

import { init as initRuntime } from "./runtime";
import { setupIdleCursor } from "./idle-cursor";
import { setupLayoutKeys } from "./layout-key";
import { setupReaderHand } from "./reader-hand";
import { setupWheelZoom } from "./wheel-zoom";

export * from "./runtime";

/** Initialize the desktop runtime and its reading gestures. */
export function init(): void {
  // First, so that every listener after it reads the renamed key.
  setupLayoutKeys();
  initRuntime();
  setupIdleCursor();
  setupReaderHand();
  setupWheelZoom();
}
export { initTabDrag } from "./tab-drag";
export { setupLayoutKeys } from "./layout-key";

export { initMermaidWindow } from "./mermaid-window-controller";
export { initMathWindow, setMathTheme, copyMathAsImage } from "./math-window-controller";
export {
  initImageWindow,
  toggleImageFitMode,
  getImageDimensions,
  copyImageToClipboard,
} from "./image-window-controller";
