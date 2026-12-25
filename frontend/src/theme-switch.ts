import { setHtmlEmbedTheme } from "./html-embed-renderer";
import { applyPictureTheme } from "./picture-theme";
import { type Theme, currentTheme, isDarkTheme, paintPageTheme } from "./theme";
import * as viewportQueue from "./viewport-queue";

/**
 * Theme that was active before `preparePrint()` switched to light,
 * or null when no print is in progress (or the theme was already light).
 */
let printSavedTheme: Theme | null = null;

/**
 * Switch the theme the document is read in. One chosen while a print is under
 * way is what the page keeps when it is over.
 */
export function setCurrentTheme(theme: Theme): void {
  printSavedTheme = null;
  paint(theme);
}

function paint(theme: Theme): void {
  paintPageTheme(theme);
  // The stylesheet repaints on the attribute alone, diagrams included: they
  // name their colours as CSS variables. Theme-aware pictures do not, because
  // their media query answers for the system rather than for the theme the
  // reader chose here; nor do HTML embeds, whose frames the page's stylesheet
  // cannot reach.
  applyPictureTheme();
  setHtmlEmbedTheme(document, theme);
}

/**
 * Force the light theme for printing, and draw everything first.
 *
 * Printed output must always be light-on-white regardless of the UI theme.
 * A print job also has no reader and no scrolling, so everything the reader
 * never scrolled to has to be rendered first. This is the only place that
 * can do it: the caller awaits this promise before opening the dialog,
 * whereas a `beforeprint` listener cannot delay the capture.
 */
async function preparePrint(): Promise<void> {
  if (isDarkTheme(currentTheme())) {
    const theme = currentTheme();
    // The same reading theme by day.
    paint(theme.replace(/^dark/, "light"));
    printSavedTheme = theme;
  }
  await viewportQueue.flush();
}

/** Whether a print is under way, from the asking until the dialog is put away. */
let printing = false;

/** Restore the theme that was active before `preparePrint()`. */
function restorePrint(): void {
  printing = false;
  if (printSavedTheme !== null) {
    setCurrentTheme(printSavedTheme);
  }
}

/** How long embedded frames get to hear of the theme they are printed in. */
const FRAMES_REPAINT_MS = 50;

/**
 * Print the document. The page is light for as long as the dialog is open,
 * since the dialog draws it again whenever a setting in it changes, and goes
 * back to its own theme when the dialog is put away. Asked again before then,
 * it does nothing: a second dialog would be drawn in whatever theme the first
 * one left behind.
 */
export async function printDocument(): Promise<void> {
  if (printing) return;
  printing = true;
  try {
    await preparePrint();
    await new Promise((resolve) => setTimeout(resolve, FRAMES_REPAINT_MS));
  } catch (error) {
    console.error("Print preparation failed:", error);
  }
  window.addEventListener("afterprint", restorePrint, { once: true });
  window.print();
}
