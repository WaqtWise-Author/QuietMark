# Quiet Mark 0.1.0

Author and Publisher: **The Author** (literal user-supplied text).

- Adopt Quiet Mark throughout product/window/About/CLI text and packaging.
- Reset root and workspace/test package versions to 0.1.0.
- Install the selected navy/champagne/ivory Q-book icon with the smooth closed
  outer join. Transparent PNG and 16/24/32/48/64/128/256 ICO frames are included.
- Native Cargo target is quietmark, output quietmark.exe. Installer, NSIS file
  association labels and Windows build paths follow the new name. GitHub Actions
  builds, verifies and uploads only the Windows x64 installer; portable and
  console builds are no longer part of the workflow. Local recipes remain available.
  The setup is uploaded directly as an EXE using `archive: false` (no ZIP).
- Bundle identifier com.theauthor.quietmark; isolate IPC from the upstream
  app. The workspace, frontend bridge and IPC method names now use QuietMark.
  User settings/history/bookmarks/notes use the renamed data paths; see
  BUILD-WINDOWS.md for migration. Source provenance is retained in PROVENANCE.md.
- Reader-only scope retains Full Screen, idle cursor, hand pan, current/default
  zoom, copying, SQL highlighting, outline/search, tabs, annotations and printing.
  Lenses/AI, MCP, HTML/Embed export and Changes/Baselines remain removed.

## fixed reader windows and Preferences sizing (21 November 2026)

- Every newly created reader starts maximized, including startup, New Window and Detach Tab. The normal external file-open route reuses the last focused visible reader (or another visible one) and opens/focuses tabs. Explicit Duplicate Tab and internal document history are retained. Explicit new-window commands remain. Remove CLI size/position flags; legacy geometry in IPC payloads is ignored, while explicit CLI open target commands and theme remain supported.
- Removed Window preferences pane, position/size/offset and file-opening configuration, default folder, matching Startup rows, obsolete helpers and schema fields. Old configuration deserializes safely and drops obsolete fields on save. Startup folder restoration remains independent: Default has no configured starting folder; Last closed restores temporary roots. No reader geometry is persisted. Runtime geometry for layout and Full Screen remains.
- Preferences opens centered on its reader's monitor using native outer bounds. First size 880 × 640 logical px; ordinary minimum 600 × 480, fitted down only when a small screen requires it. Saved independent `preferences-window.json` in local app data holds width and height only. Coalesced autosave on resize (400ms), flush on unmount, no saved position. Missing/invalid records fall back to defaults. Existing open Preferences is focused.
- Approved UI audit follow-up implemented: native caption Light/Dark sync, shared chrome tooltip, clear-in-place in Find and Palette, semantic palette/menu buttons, compact Preferences nav, responsive header/controls/sidebar focus, bounded note/menu scrolling, forced-colors and reduced-motion improvements. Native OS caption color still belongs to Windows. Existing tab style, Full Screen, reading content and annotations are preserved.
- See `WINDOW-UI-REVIEW-2026-11-21.md` for decisions and verification. Chromium representative Light/Dark fixtures passed compact Preferences (880/600/360px), clear visibility, tooltip bounds and dismissal, long note and forced-colors, and the previous tab/scroll/wheel regressions. Scoped TS and JS syntax checks and JSON Schema validation passed. New Rust and Vitest tests remain unrun: full native Windows build, GUI including monitor/DPI and actual size persistence, formatter/lint, full suites, exact schema parity and installer are pending. No new dependencies; version 0.1.0 remains.

## Duplicate Tab and reader chrome (21 November 2026)

- Document-tab menu offers Duplicate Tab: new adjacent active view of the same
  file with independent scroll, zoom and history. It uses a separate tab ID,
  shares file-scoped annotations and preserves ordinary-open deduplication.
- View revisions distinguish identical-file loads, scroll reports and Ctrl+wheel
  events; obsolete restoration callbacks cannot restore another tab's position.
- Tab strip uses the reader canvas and keeps its selected accent. Close hover
  changes icon ink rather than painting a grey block. Menu supports keyboard
  access, visible focus and bounded overflow; duplicate views show ordinals.
- Header file actions and code-copy reveal on keyboard focus; Welcome respects
  reduced motion. Current title bar remains native Windows chrome. No new
  dependency or package version change. UI review is documented in
  UI-REVIEW-2026-11-21.md and DESIGN.md.
- Focused Chromium CSS and scroll/zoom bridge checks and scoped TypeScript passed;
  Rust/Vitest tests added but native and full toolchain validation remains pending.

## Full Screen Contents depth (21 November 2026)

- Preferences → Reading → Full Screen → Maximum Heading Level: H1–H6, inclusive,
  default H6, saved automatically as `reading.fullScreen.maxHeadingLevel`.
- Filter both the right-edge ticks and Contents rows only in Full Screen, without
  hiding any document content. Normal mode shows all headings.
- Keyboard traversal and selection use visible heading IDs; the indicator and
  highlight/pinned-search colours follow visible sections. Empty filtered lists
  remain accessible and explain the absence of matching headings.
- Added configuration, filtering, keyboard, SSR and frontend regression tests.
  Scoped TypeScript and mock-DOM JavaScript checks and JSON Schema validation
  passed. Full Rust/Vitest/SSR, generated-schema parity, Windows GUI and installer
  verification remain pending. Version 0.1.0 is retained.

## Previous corrections (20 November 2026)

- Corrected the single failing Windows history-search test in `visits.rs`:
  fuzzy matching is allowed across path components; the test now validates both
  fuzzy and exact searches and a nonmatching query. The search engine is unchanged.
- Replaced the unconditional WebView2 bootstrapper step with pre-install registry
  detection across machine/user and x86/x64 registry views. The official Microsoft
  Bootstrapper is signature-checked during the build and embedded, runs silently
  only when needed, and is followed by verification before app files are copied.
  On failure the installer reports guidance and stops; the uninstaller retains
  the shared runtime. See `platform/windows/installer.nsi` and `webview2.nsh`.
- Added a real Windows CI installer smoke test (silent install, prerequisite
  verification and uninstall). Changed the final artifact upload to a single raw
  setup EXE with seven-day retention; no GitHub Release or extra artifact is created.

Previous release verification (before the complete internal rename): 388 frontend tests, 608 Rust tests/doctests and 66 portable
production/model/UI/CLI tests passed (1,062 total). Frontend lint/types/build,
Rust formatting and core/harness Clippy passed. PNG transparency, all ICO sizes,
manifest identity, workflow YAML and direct EXE upload path were checked.
For the full internal rename, static checks confirmed the dependency graph,
manifest paths, syntax of JS/TS sources and removal of the former brand name.
A later native Windows regression run reported 628 passed and one failed test,
which is addressed by the correction above. The new NSIS template compiled with
test payloads on Linux via NSIS 3.11; Dioxus TOML and workflow YAML were validated.
The latest native Windows build, installer smoke test, and direct upload have
not been executed here. Run Windows CI and the BUILD-WINDOWS.md acceptance
checklist before release.

## Latest checkpoint — release hardening (21 November 2026)

This checkpoint implements the approved pre-release review. The version remains
0.1.0; prior feature behavior and user data are retained. See
`PRE-RELEASE-REMEDIATION-2026-11-21.md` for the exact evidence and outstanding checks.

- Corrected stale Portable Test Harness extraction, added the AppState view
  revision and regression tests for the real maximized policy, zoom and tab
  transfer traversal. Portable tests are model/contract tests, not a portable
  application build. They are included in `just ci` along with strict lint.
- One manually dispatched Windows bundle workflow; removed separate `ci.yml`.
  Pinned formatters and generated schema run on the disposable checkout before
  strict checks; diff is logged, diagnostics retained on failure. Only a
  successful run publishes a direct setup EXE. Added Just archive SHA-256 check.
- Installed GUI smoke test opens two Markdown files via the actual IPC ready
  contract, reopens the first, closes, uninstalls and checks removal and WebView2.
  Ready reporting now rejects missing, stale or error pages and nested document
  markers rather than silently succeeding after a wait.
- Removed ineffective `--open=screen` routing and retained old IPC values as
  last-focused behavior. Explicit new-window and detach remain maximized.
- Preferences centers within the actual Windows monitor work area (taskbar
  excluded), uses physical outer window bounds and logical saved dimensions,
  preserves pending failed writes for retry and avoids storing DPI transitions.
- Native button activation and tab/menu navigation stay with their controls;
  preserve F11/Escape and the special Contents row activation. Tab labels are
  grouped once by path, stable across reorder. Pending anchors win over stale
  read position; transferring tabs are avoided in keyboard/close navigation.
- Shared tooltip handles dynamic labels and removal, disabled/mounted controls;
  document titles unchanged. Raw HTML Allow explicitly restricted by guidance
  to trusted documents; Filter is still default, with control-prefix regression.
- Actual local verification: Chromium fixtures for Light/Dark, narrow layout,
  tooltips, search, keyboard single activation, same-path delayed scroll/zoom
  and readiness (shortened waits) passed. Scoped wheel TS typecheck and parser,
  archive, schema and lockfile checks passed. Pinned Rust and dependencies were
  unavailable; full workspace/portable Rust, Vitest, strict format/lint/type,
  exact generated schema, PowerShell and native installer/GUI NOT run here.
  Native mixed-DPI, duplicate detach, preference restart and clean runtime
  acceptance remain required. No GitHub Actions minutes were used by this task.




## Find in Document update — 2026-11-22

- Enter now selects the first result and advances on later presses, retaining
  the query. Shift+Enter reverses; both directions wrap.
- Add Previous/Next buttons, F3/Shift+F3, an accessible current/total status and
  No results with disabled navigation. Restore normal Tab focus traversal.
- Keep Pin Search explicit and preserve its query/current result. Clear restores
  overlapping pinned highlights; no-result navigation never falls back to pins.
- Preserve selection across pin/reload reapplication, use the live query for
  navigation, and guard Find teardown and delayed pinning during tab changes.
- Correct overlapping-match text duplication in the rendered document.
- Update the product context, design/build checklist and regression coverage.
  Host checks pass; native Windows build/GUI/installer acceptance remains pending.
