# QuietMark 0.49.0 — Hand scrolling and Ctrl+wheel zoom

Updated 20 November 2026 from the owner-tested v0.48.0 source. This package
contains source/build configuration, not a built Windows executable.

## Changes

### Hand scrolling in distraction-free full screen

- Blank reading space displays an open hand (`grab`). A primary-button press
  displays a closed hand (`grabbing`) and vertically pans the document.
- Moving the hand down moves toward earlier content; moving it up reveals
  later content. Movement is immediate and clamps at document boundaries.
  Reversing at a boundary responds without an overshoot dead zone.
- Text hit-testing uses rendered DOM text rectangles, including separate wrapped
  lines, to keep normal text selection available. Paragraph padding and the
  blank area after a line can initiate a pan.
- Links, controls, editable fields, code blocks, tables and media retain their
  existing interactions. Modified, touch, pen and secondary-button gestures
  do not start panning.
- Pointer capture, synthetic-click suppression and cleanup cover release,
  cancellation, capture loss, blur, overlays, full-screen exit and document
  changes. Escape cancels an active pan before the existing full-screen key
  interceptor; the next ordinary Escape retains the normal full-screen behavior.
- The existing idle-cursor preference stays effective. Holding/dragging keeps
  the pointer visible; release restarts the configured idle delay. Grab/grabbing
  cursor rules allow the existing hidden-cursor rule to take precedence.

### Current Zoom with Ctrl+wheel

- Ctrl+wheel up/down changes the active reader's Current Zoom in both normal
  and distraction-free reading. The existing zoom methods normalize to 10
  percentage-point steps within 50–500%.
- The native browser zoom gesture is prevented before nested/default handling.
  Ordinary wheel scrolling remains available. Small trackpad deltas accumulate
  into steps; large/line/page wheel events produce one step each.
- Requests include the displayed file path. The Rust state accepts a request
  only while that file is still the active readable document, preventing queued
  events from changing a newly selected tab.
- A bottom-centre `Zoom N%` notice uses the actual applied level and disappears
  one second after the final update. It also reports the correct clamped level
  at either zoom limit. Feedback arriving for an old document is ignored.
- Current Zoom in an already-open Preferences window follows the originating
  reader through a separate notification channel. Notifications cannot issue
  zoom commands or edit Default Zoom. Other reader windows are filtered out.
- The normal per-tab zoom/history behavior continues through the existing tab
  snapshot/restore path. Reader gestures are set up by the desktop entry;
  exported pages and standalone image/math/diagram controllers keep their
  existing interaction ownership.

## Main implementation locations

| Area | Source |
|---|---|
| Pan lifecycle and pointer capture | frontend/src/reader-hand.ts |
| Text geometry | frontend/src/text-hit-test.ts |
| Wheel handling and percentage notice | frontend/src/wheel-zoom.ts |
| Desktop initialization/API | frontend/src/main.ts and api.ts |
| Rust wheel bridge | crates/quietmark/src/components/app/wheel_zoom.rs |
| Existing zoom methods and document guard | crates/quietmark/src/state/app_state/zoom.rs |
| Live Preferences updates | events.rs, app/listeners.rs and preferences_view/current_zoom.rs |
| Hand/hidden cursor styles | frontend/style/components/distraction-free.css |
| Notice styling/print exclusion | action-feedback.css and print.css |

No new application runtime dependency or configuration setting was added.
The portable verification harness now uses Tokio and Dioxus Document to check
real asynchronous notification logic and compile the bridge without WebView2.

## Completed verification

| Check | Result |
|---|---|
| Frontend Vitest | 489 passed in 44 files |
| Frontend TypeScript and Oxlint | Passed |
| Frontend formatting | Passed |
| Vite production desktop/page/embed builds | Passed |
| Portable Rust model/reader/UI/bridge checks | 53 passed |
| Portable harness Clippy with warnings denied | Passed |
| Rust config/keybindings/Markdown/LSP/types/page regression tests/doctests | 678 passed |
| Workspace and portable Rust formatting | Passed |

The frontend tests cover blank vs actual/wrapped text, both pan directions,
boundaries, preserved controls, cancellation, synthetic clicks, idle-pointer
integration, ordinary vs Ctrl+wheel behavior, smooth deltas, notice timing,
late requests and Escape ordering with the real keyboard interceptor.
Portable Rust tests exercise production zoom limits/document guards, bridge
JSON, and live Preferences updates using Dioxus/Tokio. DOM geometry is mocked
in happy-dom; these tests do not establish browser pixel or native mouse behavior.

A complete Windows executable/installer and real Windows GUI interaction were
not built/run here. The host limitation established in 0.48.0 remains: the full
Windows native dependency build needs Microsoft lib.exe. Local Chromium startup
was also previously blocked by the host socket policy; no successful browser
pixel test is claimed for this update.

## Windows acceptance

1. Run `just verify`, `just build` and `just verify-bundle`.
2. Enter F11. Hover blank margins, paragraph padding and actual text (including
   wrapped lines, Arabic and mixed direction text). Check grab vs text cursors.
3. Pan up/down; reverse at the first and last page. Release over text/links and
   outside the WebView. Verify no link click or text-selection side effect.
4. Select/copy text normally and check links, code blocks, tables, images,
   media controls, context menus and the existing side mouse buttons.
5. Test idle hide during hover and after panning with the default three seconds,
   one/ten seconds and the disabled setting. Check lost capture, Alt+Tab,
   Escape during a drag, F11 exit, a new document and tab changes.
6. In normal and full-screen reading, use Ctrl+wheel over the document and
   sidebar. Verify 100→110→120%, reverse, minimum/maximum, smooth trackpad
   deltas, and a single zoom operation rather than browser + document zoom.
7. Leave Preferences open: Current Zoom must track the originating window.
   Verify Default Zoom and other open reader windows are unchanged.
8. Check the percentage notice refreshes and hides after one second; rapid
   tab changes must not display old feedback or zoom the wrong tab.
9. Confirm ordinary scrolling, menu/keyboard zoom, each tab's saved zoom,
   detach/reorder, reading anchors, copy-document, maximized startup and
   long-document print/PDF output. The notice and application chrome must not print.
