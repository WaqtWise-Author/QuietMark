const mediaQuery = "(prefers-color-scheme: dark)";

/**
 * A theme name as it appears in `data-theme`, e.g. `light`, `dark_beam`.
 *
 * The set of names is decided on the Rust side; the
 * stylesheet carries a token block for each. Nothing here enumerates them, so
 * a theme is added without touching the frontend.
 */
export type Theme = string;

/** Whether a theme paints a dark canvas, by the same rule the stylesheet uses. */
export function isDarkTheme(theme: Theme): boolean {
  return theme.startsWith("dark");
}

export function getSystemTheme(): Theme {
  return window.matchMedia(mediaQuery).matches ? "dark" : "light";
}

/** Where the page's own theme is named, beside the interface's `data-theme`. */
const PAGE_THEME = "data-page-theme";

/**
 * The theme the document is read in, or the system's when none is named.
 *
 * The interface has a palette of its own, on the root's `data-theme`. What is
 * drawn into the document — diagrams, embeds, pictures that come in two
 * versions — answers to this one instead.
 */
export function currentTheme(): Theme {
  const root = document.documentElement;
  return root.getAttribute(PAGE_THEME) || root.getAttribute("data-theme") || getSystemTheme();
}

/** Where the document's own colours are resolved: the page, once there is one. */
export function pageElement(): HTMLElement {
  return document.querySelector<HTMLElement>("[data-page]") ?? document.body;
}

/** Name the page's theme, on the root and on every page already drawn. */
export function paintPageTheme(theme: Theme): void {
  document.documentElement.setAttribute(PAGE_THEME, theme);
  for (const page of document.querySelectorAll<HTMLElement>("[data-page]")) {
    page.setAttribute("data-theme", theme);
  }
}

/**
 * Keep the page's theme in step with `quietmark:theme-changed`.
 * Intended for child viewer windows (Math, Image) where only the attribute
 * needs to be updated. Main window uses its own listener with additional logic.
 */
export function setupThemeSync(): void {
  document.addEventListener("quietmark:theme-changed", ((event: CustomEvent) => {
    const detail: unknown = event.detail;
    const theme: Theme = typeof detail === "string" && detail !== "" ? detail : getSystemTheme();
    paintPageTheme(theme);
  }) as EventListener);
}
