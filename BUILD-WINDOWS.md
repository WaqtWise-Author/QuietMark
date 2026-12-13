# Quiet Mark 0.1.0 — Windows source

Author: **The Author**. Publisher: **The Author**. Native Cargo package: `quietmark`.

## Supported platform and tools

Windows 10/11 x64 with MSVC. Install Visual Studio C++ Build Tools and Windows
SDK, the pinned Rust toolchain from rust-toolchain.toml, Node 24, pnpm 10.34.4,
PowerShell 7, Just, NASM, NSIS and Dioxus CLI 0.7.10. WebView2 is required at
runtime. Use a Visual Studio developer PowerShell.

```powershell
just fmt            # Normalize source with the pinned formatters
just ci             # Strict format, lint, workspace and portable tests, docs
just build          # Desktop GUI and NSIS installer
just verify-bundle  # Verify x64/GUI subsystem, static CRT and app icon
just portable       # Optional manual staging of the verified GUI executable
just standalone     # Optional manual console-subsystem desktop launcher
```

There are no `page` or `mcp` subcommands. The optional console build still opens
files and accepts desktop launch options. `--open=new` is an explicit new
maximized reader. `--open=screen` is removed; older IPC CurrentScreen values
are treated as LastFocused. Neither custom reader geometry nor monitor routing
is configurable. Frontend build now emits only
the desktop bundle; external page/embed runtimes and their library bundles are
removed. Mermaid, KaTeX, highlight.js (including SQL), html2canvas and HTML code
fence rendering remain available inside the reader. The four heavier libraries
are dynamically imported by the features that need them; Vite emits lazy chunks
under `assets/frontend/chunks/` rather than loading all of them through the
initial entry script.

## Frontend asset build and runtime loading

Run `just frontend::assets` (or the parent `just build` / `just ci` recipe) to
install the locked frontend dependencies and produce the production Vite bundle.
The Vite sync plugin copies the complete output—including all generated
`chunks/*.js` files—into `crates/quietmark/assets/frontend/`. Do not copy only
`main.js` and `main.css`: dynamic imports need their corresponding chunks at
runtime.

`crates/quietmark/build.rs` recursively enumerates emitted JavaScript and CSS
files and writes the manifest used by the desktop asset protocol. Debug builds
serve files from the generated directory. Release builds compress and embed all
manifest entries into the executable. The entry assets use versioned URLs;
lazy chunks are revalidated (`Cache-Control: no-cache`) so a chunk from an
older executable is not silently reused.

Release assets are decompressed on first request and stored in per-asset
`OnceLock<Vec<u8>>` values. This avoids repeated decompression across windows,
but also means a chunk that has been requested remains resident for the life of
the process. The JavaScript loader similarly keeps a resolved library in its
module context. Lazy loading reduces startup work for unused features; it does
not guarantee memory reclamation after a feature has been used.

Before release, verify a plain Markdown document, highlighted code (including
SQL), math, Mermaid diagrams, math/diagram child windows, and image capture/copy.
Then run the full Windows installer and reader smoke test below. A successful
asset build alone is not proof of native runtime correctness.

## GitHub Actions

Use **Actions → Quiet Mark Windows x64 → Run workflow**. This is the single
manual release workflow (`.github/workflows/bundle.yml`); the old separate
`ci.yml` is removed to avoid duplicate minute consumption. Upload the complete
source tree as a replacement, including deletions. The workflow uses pinned
formatters, regenerates the schema from production types,
and checks formatting, frontend lint/typecheck, workspace and portable Clippy,
Rust tests/doctests, Vitest and strict documentation in separate steps. Frontend
installation and production asset building occur once. Both Rust workspaces are
cached, including on failure where the cache service permits; pnpm and Dioxus CLI
caches are saved after successful installation/verification on cache misses.
Cargo tests use `--no-fail-fast`; independent stages run after failed checks when
their prerequisites are available. Release requires actual success in all required
stages. Local `just ci` remains available. Normalization is of the disposable runner
checkout only, never a commit back to the repository; review the logged diff.
The final Release Verification Summary distinguishes passed, failed, cancelled and
not-run stages. Failure diagnostics include stage logs and the summary, not only
the formatting patch. No error is suppressed. It then builds
and verifies the native binary and silently installs the real setup, launches
its GUI, probes readiness of two documents and a return to the first, closes
and uninstalls it before upload. Each IPC tab activation runs in the receiving
reader’s Dioxus runtime and scope; cross-window tab transfer uses the source
reader’s scope. The smoke test retains reader/probe stdout and stderr with
Rust panic backtraces enabled. A crash or false readiness blocks publication. It builds and uploads only
the Windows NSIS installer from `target/dx/quietmark/bundle/**/*-setup.exe`.
`actions/upload-artifact@v7` uses `archive: false`, so the single setup EXE is
published directly under its own filename (no ZIP) with seven-day retention.
No portable or console build or upload is performed in GitHub Actions.
The optional local recipes above remain available for manual builds.

Portable mode requires WebView2 already installed; the installer can download
it when absent. Both use normal per-user data directories. No user data is
removed by the source cleanup or advanced-feature removal.

### WebView2 prerequisite

`just build` downloads the small official Evergreen bootstrapper and checks
its Microsoft Authenticode signature before embedding it in the NSIS installer.
The generated file under `platform/windows/.webview2/` is not source controlled.
If invoking `dx bundle` directly, first run `platform/windows/prepare-webview2.ps1`.

The custom NSIS template is based on Dioxus CLI 0.7.10. Before copying any
Quiet Mark files, it checks the WebView2 `pv` registry value in machine and
current-user registry views. An existing version greater than 0.0.0.0 needs no
download or reinstall. Otherwise it runs the embedded bootstrapper quietly,
checks the registry again, and proceeds only when WebView2 is detected. If the
prerequisite cannot be verified, it stops with guidance to install it manually.
The Quiet Mark uninstaller never removes WebView2.

The Windows bundle workflow also runs a silent installation test in an isolated
runner directory before uploading the installer. On a clean Windows test VM,
verify the following cases before release:

- WebView2 installed system-wide or for the current user: no bootstrapper run.
- No WebView2: setup installs it and then installs Quiet Mark.
- Missing WebView2 with no internet: setup reports failure; no Quiet Mark files
  or registration are written.
- Uninstall Quiet Mark: WebView2 and user reading data remain installed.

## Reader behavior to preserve

- Maximized startup, tabs/reorder/detach and current-document reading position.
- Full Screen via its button, menus, F11 or Escape. The tooltip says Full Screen.
- Saved full-screen margins, maximum Contents heading level H1–H6 (default H6),
  idle cursor delay/off setting and blank-space hand
  dragging. Text selection, links, copy-code and Copy Document Content.
- Current/default zoom, Ctrl+wheel and the temporary percentage feedback.
- Fixed Light/Dark, document typography, outline, search, local links, images,
  SQL/code highlighting, tables, bookmarks, notes/highlights and printing.

The full-width layout state/CSS is retained because Full Screen uses it.
RenderedSource moved from lenses to state/rendered_source.rs; it preserves
source-copy and generation checks for highlights. IPC/quietmark-lsp is retained for
single-instance file handoff and normal window coordination. No MCP server,
AI provider, standalone HTML export/embed reader, or baseline comparison remains.

## Verify on Windows before release

Run the full workflow, then open a SQL Markdown book. In addition to the
checks below, confirm that a plain document opens without requesting the
Mermaid/math/capture chunks; opening a document with each feature requests the
corresponding chunk and renders it correctly; repeated feature use does not
issue duplicate concurrent imports; and a second reader window can load the
same features. Verify startup and external file opens in an already running
process, then check tabs, Full Screen/Contents, text and document copying, SQL
highlighting, hand scrolling, cursor hiding, current/default zoom,
search/highlights, links and printing. Check settings and command palette have
no Lenses/AI or Changes controls. Existing config files with removed fields
should still load their normal reader settings; old removed-action shortcuts
are treated as unknown and skipped by the existing binding resolver.

### Fixed reader windows and Preferences acceptance

- Launch with no file and with multiple files. New Window and Detach Tab must
  start maximized, even with old config geometry and fileOpen values. Manual
  Restore Down/resize, maximize, F11/Escape remain separate native behavior.
- External Explorer file opens use tabs in the last visible reader; with no
  visible reader a new maximized reader opens. Existing file focuses its tab;
  explicit Duplicate Tab still duplicates. CLI `--size`/`--position` are removed.
- Preferences must have no Window tab; Startup must have no size/position rows.
  Old config should load; save another setting and check obsolete fields omitted.
- Delete only the test VM's `preferences-window.json` before first-open test.
  Preferences opens 880×640 logical pixels and centered on the opener monitor.
  Resize to e.g. 1100×750, move it away from center, close/reopen, then quit and
  restart the app; size should persist but position should re-center. Check file
  contains only width/height. Repeat closing immediately after resize, corrupt
  file fallback, switching to a smaller monitor, and 125/150/200% mixed DPI.
- Verify native Light/Dark caption follows app palette, distinct Clear/Close
  Search actions, keyboard and IME behavior, focused Palette rows, tooltip
  hover/focus/edge/Escape, short Notes, high contrast scrollbar and narrow shell.
  Test all Preferences sections and long keybindings at the smallest window.
- Native geometry, full Rust/Vitest, format/lint, exact generated schema,
  WebView2 GUI and installer have not been executed in the current environment.
  See WINDOW-UI-REVIEW-2026-11-21.md for checked fixtures and remaining gates.

### Duplicate Tab and interface acceptance

- Right-click an active `.md` tab and choose Duplicate Tab. Verify adjacent active
  copy, same file/title, two visible ordinal labels and unchanged source view.
  Scroll the new tab to another chapter; switch back and forth and confirm both
  anchors and current zooms are independent. Repeat with more than two copies.
- Duplicate a background tab, one with long filenames, and one with link back/
  forward history. Verify history, closing one copy, reordering, detaching and
  closing other tabs continue to address stable IDs. Regular open of the same
  file must not create a third copy, and Welcome/transfer duplication is disabled.
- Rapidly alternate duplicates during loading/diagram settlement, Ctrl+wheel
  each tab, and ensure old scroll/zoom callbacks cannot overwrite the active
  view. Check links, search, annotations, reload, file watcher, F11/Escape, saved
  Full Screen maximum heading depth and current/default zoom independence.
- Windows Light/Dark, normal/high contrast, a warm palette, native OS accent,
  DPI 125/150/200% and maximum icon scale: verify chrome match (OS caption may
  follow system settings), no grey rectangle on Close hover, clear active tab,
  consistent focus outlines, truncation, horizontal scroll, and reachable Plus.
- Open the tab menu by right click and by Context Menu key/Shift+F10. Check
  enabled first item focus, arrows/Home/End, Enter, Escape and outside dismissal.
  At short/narrow window sizes check menu scrolling and position. Use keyboard
  to reveal Header and code copy actions. Verify print excludes tabs and normal
  Full Screen hides the same controls as before.
- The 21 November review uses representative Chromium fixtures and test doubles,
  not a real Windows UI session. Run `just fmt`, `just verify`, the Windows GUI
  checklist and GitHub Actions bundle validation before distribution.

### Markdown heading-divider acceptance

- In Preferences → Markdown → Headings, toggle the H1/H2 divider off and on.
  Verify only the bottom border disappears/reappears; heading size, spacing,
  IDs, Contents navigation and scroll position remain unchanged. Confirm the
  choice is saved across restart and reaches every already-open reader window.
- Open a configuration created before `typography.showHeadingBorders` existed;
  verify the missing field defaults to enabled and preserves the existing H1/H2
  divider. Then disable it, restart, and verify it remains disabled.

### Full Screen Contents depth acceptance

- On a fresh config and on an older config without `maxHeadingLevel`, verify H6
  is selected and all heading levels appear in Full Screen.
- Open a Markdown file containing H1–H6 and select each maximum level. Hover and
  click the right-hand strip: both ticks and rows contain only levels at/below
  the chosen maximum (H3 includes H1, H2, H3). All Markdown content remains visible.
- Walk the list with the existing Contents keys and confirm with Enter; verify
  only visible headings are visited and the Full Screen panel remains open.
- With a Contents row focused, change depth from Preferences. Verify focus remains
  if the row is visible and clears if hidden; the current-heading marker and hit
  dots update without moving the document. Check highlights and pinned searches
  in hidden subsections remain visible under the appropriate displayed section.
- Open a document whose headings are all deeper than the selected level and
  verify that the disclosure is still available and the empty message appears.
- Exit Full Screen with Escape/F11; normal Contents again shows all levels.
  Re-enter Full Screen, switch tabs/windows, and restart: the saved maximum
  persists. Reset to H6, and verify the setting is available with cursor hide off.
- Check the six options at the minimum Preferences size, in Light and Dark.
  Verify heading links, search, marks, copy, scroll position and zoom still work.

The 21 November Contents update passed scoped TypeScript, mock-DOM JavaScript
assertions and JSON Schema validation; full native build/test, frontend suite,
SSR and exact generated-schema parity remain unverified in this environment.

The preceding release's documented host-compatible suites and production
assets were verified on Linux, not a native Windows executable/installer or GUI
session. The full internal rename has received static checks of the package
graph, source names, configuration files and JavaScript/TypeScript syntax;
rerun `just fmt`, `just test` and Windows CI to validate the renamed build.
The history fuzzy-search regression test was corrected and the custom NSIS
template was compiled with NSIS 3.11 using test payloads. The updated Windows
installation, uninstall, and direct-download behavior still require native CI
verification.
Historical RELEASE-NOTES files describe past versions. See QuietMark_Context.md
and RELEASE-NOTES-0.1.0.md for the current identity and verification.

## Compatibility and provenance

Workspace crate/directory names, the JS bridge and the IPC method namespace now
use QuietMark identifiers. Config and reader data are stored in the `quietmark`
directory under `%APPDATA%` and `%LOCALAPPDATA%`, respectively.
When upgrading from a build that used the previous directory names, close the app,
back up the old configuration and local-data directories, and copy their contents
into the corresponding `quietmark` directories before launching. Do not overwrite
newer files if the destination already exists. The old data is not deleted.
External IPC clients must use the new `quietmark/` method namespace.
The application bundle/IPC identifiers are com.theauthor.quietmark and
com.theauthor.quietmark.sock. Original source attribution is in PROVENANCE.md.

The configuration schema identifier is urn:quietmark:config:0.1.0. The schema
is shipped in schemas/config.schema.json; no new hosted repository URL was
invented. Editors can associate the local schema file with configuration.



### Find in Document acceptance checklist (2026-11-22)

- Ctrl+F opens/refocuses Find; selection-seeded queries still work. Type a
  repeated word and verify highlights/count appear without moving the page.
- First Enter goes to hit one; repeated Enter and Next visit every hit in order
  and wrap. Shift+Enter/Previous reverse and wrap. F3/Shift+F3 work both from the
  field and from reading content. A one-hit query remains on that hit.
- The query remains in the field after Enter, button navigation and Pin. Pin is
  explicit, preserves the current result and still persists through app restart.
- Clear leaves the field open/focused, removes temporary marks and restores
  overlapping pins and user annotations. Empty and unmatched queries never
  navigate unrelated pinned results. No results disables Previous/Next.
- Tab/Shift+Tab traverse controls. IME Enter confirms composition without finding
  or pinning. Enter/Space on a focused button activate it exactly once. Verify
  named buttons, status announcements, dark/light/high-contrast and narrow layouts
  at normal and enlarged icon sizes.
- A changed query starts its next Enter at hit one. Pin changes/reload preserve
  the current index without scrolling. Rapid input then Enter uses the live
  text. Rapid close/reopen/tab changes do not clear a newer field or retain
  detached result elements. Saved document positions remain independent.
- In Full Screen, Ctrl+F exposes Find; navigation centers visible hits. Escape
  first exits Full Screen under the established rule. In normal mode it closes
  Find. Custom bindings in keys.toml remain intact; reset an explicit legacy
  Enter-to-Pin override when testing the new shipped preset behavior.
- Search remains limited to its existing rendered-text scope. Fenced code,
  cross-format phrases, Match Case and Whole Word are follow-up features.
