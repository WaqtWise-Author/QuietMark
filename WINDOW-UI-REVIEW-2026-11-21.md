# Quiet Mark — Window simplification and approved interface follow-up

21 November 2026 • Source version 0.1.0

## Approved product behavior

- All newly created reading windows, including first startup, explicit New Window, detach, and the fallback for external opens with no visible reader, use the same native `.with_maximized(true)` builder. Manual restore/resize/minimize during a session and F11/Escape remain distinct from startup. No custom reader size, position, cascade, or geometry inheritance remains. A detached tab no longer uses the drop point as window bounds; Windows selects its monitor.
- Ordinary file opens use a new tab in the last focused visible reader (fall back to another visible reader if needed); an already open file is focused rather than duplicated. Explicit Duplicate Tab is unchanged. Internal document link navigation retains the existing per-tab history. Explicit new-window commands remain available; the CLI's explicitly requested `--open=new` / `--open=screen` are not preferences. CLI `--size` and `--position` were removed to prevent exceptions to the maximize policy. Legacy IPC geometry fields still deserialize for wire compatibility, but are not applied.
- Window is removed from Preferences navigation, related properties and schema, startup size/position rows, default-folder picker, and unused components/styles. Old config values are ignored and omitted on the next config save. The separate Startup choice for restoring prior temporary roots remains; Default starts with saved places and the opened file's parent, not a configurable folder. Theme, zoom and panel startup choices remain. Reader runtime dimensions still exist for layout, but are no longer written to state.json.
- Preferences is one independent resizable window. Initial client size 880 × 640 logical px, minimum 600 × 480 when the monitor permits. Parent monitor geometry is used to choose the screen; center is recalculated using actual outer size, including native frame. Save only valid changed logical width and height in `%LOCALAPPDATA%/quietmark/preferences-window.json`, with a 400ms coalescing loop and flush on unmount. Missing/corrupt/too-small stored geometry falls back to defaults. A smaller screen fits the preferred size to its bounds without replacing the stored preference if opened without resizing. No stored X/Y. An already-open Preferences is focused, never duplicated or forcibly moved.

## Approved UI follow-up — implementation

| Surface | Implemented |
|---|---|
| Native caption | Initial native Light/Dark theme and live palette-driven theme sync in reader, settings and auxiliary windows; Windows still owns accent, snap, resize and high-contrast caption rendering. |
| Find and Palette | Separate clear buttons, reserved slots, accessible names, return focus to input. Palette result actions use native buttons. Existing keyboard engine continues to own custom navigation and IME interception. |
| Shared tooltips | One desktop chrome tooltip owner in `hooks/chrome_tooltip.js`, styled with semantic tokens, delayed hover and keyboard focus, viewport clamp, Escape/blur/scroll dismissal. Reader links keep existing link previews. |
| Header and sidebar | Narrow-width redundant actions progressively collapse; corresponding app-menu commands remain. Focus reveals sidebar actions, rail focus has an outline, and document labels retain truncation. |
| Preferences | Six main sections plus About; compact horizontal scrolling navigation at widths up to 680px, independently scrolling settings, wrapping option/segment controls and responsive slider labels. |
| Menus and notes | Native menu buttons, viewport-bounded menus and leaf collision handling, focus treatment. Notes have bounded scrolling at short viewport heights, without changing saved annotations. |
| Accessibility | Reduced motion and forced-colors scrollbar fallback; existing reader indicator and Full Screen behavior retained. |

## Verification actually performed

- Chromium using production CSS, representative Light/Dark theme role values and HTML fixtures: Preferences navigation layout at 880/600/360px, no horizontal content overflow in the tested Startup pane; search clear visibility, narrow header behavior, actual tooltip JS hover/collision/dismissal, long note internal scrolling, forced-colors scrollbar mode. Passed.
- Re-ran earlier Chromium tests on actual production tab CSS and extracted/compiled reader scroll/wheel bridges with test doubles: Light/Dark canvas equality, close hover stability, narrow tab overflow, same-file scroll restore race, wheel identity and feedback. Passed.
- Scoped TypeScript strict check on wheel-zoom, keyboard-interceptor and submenu-fit; JS syntax check of chrome-tooltip; JSON Schema validity and local `$ref` resolution, removed field check. Passed. These do not prove desktop compilation or exact schemars generation.
- Added Rust tests for legacy config removal, fixed routing fallback, absence of Window pane, CLI help, Preferences geometry defaults/roundtrip/invalid size/negative monitor origin/small display clamping; portable harness includes production geometry module. These Rust tests were not executed here. The submenu-fit Vitest regression was updated; full Vitest has not run here.
- No Rust/cargo/rustfmt, pinned pnpm/dependencies, Windows/WebView2 or native installer environment available. Native resize lifecycle, mixed-DPI positioning, OS caption and keyboard/focus behavior, full suite, exact generated schema parity, lint/format, build and installer remain release gates. The Premium skill's packaged strict auditor/designmd lint were not run. Representative Chromium fixtures are not a running Quiet Mark executable.
