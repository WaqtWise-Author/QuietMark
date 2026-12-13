/** The app entry point; rendering libraries are loaded by the feature that needs them. */

import { init as initRuntime } from "./runtime";
import { setupIdleCursor } from "./idle-cursor";
import { setupReaderHand } from "./reader-hand";
import { setupWheelZoom } from "./wheel-zoom";

export * from "./runtime";

/** Initialize the desktop runtime and its reading gestures. */
export function init(): void {
  initRuntime();
  setupIdleCursor();
  setupReaderHand();
  setupWheelZoom();
}
export { initTabDrag } from "./tab-drag";

export { initMermaidWindow } from "./mermaid-window-controller";
export { initMathWindow, setMathTheme, copyMathAsImage } from "./math-window-controller";
export {
  initImageWindow,
  toggleImageFitMode,
  getImageDimensions,
  copyImageToClipboard,
} from "./image-window-controller";
