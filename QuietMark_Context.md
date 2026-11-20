# Quiet Mark — Project Context

Current source is **Quiet Mark v0.1.0**, updated 20 November 2026. Author and
Publisher are both **The Author**, exactly as requested. The selected icon is
the navy/champagne/ivory closed-Q and open book; production PNG/ICO assets are
integrated. Native package/executable is quietmark/quietmark.exe. GitHub Actions
produces only a direct, unarchived Windows x64 setup EXE. This checkpoint includes
the history-search regression correction, WebView2 prerequisite fix, and direct
installer upload. See RELEASE-NOTES-0.1.0.md.

## Current goal and user workflow

The user reads a SQL book stored as Markdown. Keep the reading experience:
maximized startup, local file/folder opens, tabs/reorder/detach, outline and
search, links, syntax highlighting (SQL and all other supported languages),
code/table/text/image copying, Copy Document Content, bookmarks/highlights/
notes and reading position. Full Screen retains F11/Escape, adjustable margins,
1–10 second idle cursor hiding/off option, blank-space grab/pan scrolling,
normal text selection and links. Ctrl+wheel changes current document zoom only,
shows a temporary percentage, and updates an open Preferences window; saved
default zoom remains independent. Light/Dark are fixed modes with one-time
legacy Auto migration. Printing remains.

## Removed systems

1. Lenses/AI: provider/agent runners, model/key handling, recipes, jobs and
   caches, UI/settings/context menus/header controls, actions and frontend
   runtime/CSS. AI-answer detached rendering and its feature-specific tests
   were also removed.
2. MCP: the complete server crate, CLI subcommand and dependencies. Keep
   quietmark-lsp/IPC: the desktop needs single-instance file handoff, readiness and
   normal window coordination. A retained local IPC method is not an MCP server.
3. HTML export/external Embed: quietmark-page and quietmark-frontend crates, CLI command,
   page/embed entry points, separate library bundles, external embed stylesheet,
   scoped stylesheet build plugin and standalone idle backfill. Desktop Vite
   now builds main.js/main.css/sprite only. Local HTML code fences remain reader
   content; KaTeX, Mermaid and image/diagram capture are still supported.
4. Changes/Baselines: stored-version comparison logic, snapshots, UI/settings,
   gutter marks/counts and heading dots, actions/default keys and frontend
   runtime/CSS. No user-data directories were deleted. Historical files on an
   existing Windows installation are not erased by source changes.

## Architecture and shared contracts

- Remaining workspace crates: quietmark (native Windows app), quietmark-config,
  quietmark-keybindings, quietmark-lsp, quietmark-markdown and quietmark-types. The native package is quietmark; all support crates use the QuietMark namespace. Rust toolchain 1.99.0,
  Dioxus 0.7.10/WebView2, Windows MSVC x64; frontend Node 24/pnpm 10.34.4/Vite.
- RenderedSource moved from lenses.rs to state/rendered_source.rs and is
  re-exported by state.rs. Keep immutable source, path and monotonic generation:
  Copy Document Content and highlights use them to reject stale work.
- FileViewer loads Markdown, owns render generation/profile, highlights,
  file watch/reload, link previews and search reapplication. It no longer does
  any baseline comparison or AI lifecycle work.
- Shared full-width state/CSS/content_uses_full_width remain because Full Screen
  relies on them, although the independent toolbar button is gone.
- Config serde ignores old advanced fields and omits them on the next save.
  Unknown old shortcut IDs are skipped by the existing resolver; remaining
  shortcuts still load. No removed-feature placeholder actions were added.
- PreferencesTab has seven main navigation tabs plus its separate About entry.
  Both its production enum/implementation and desktop CLI declarations/tests
  are compiled by the portable host harness to catch native-only drift.
- Header/source copy and current zoom are protected by existing production
  contract tests. Highlight and full-screen gutter CSS after the removed
  Changes section was retained byte-for-byte.

## Verification of this checkpoint

Historical verification (before the complete internal namespace rename):
**388 frontend tests in 39 files**, **608 Rust tests/doctests** across config,
keybindings/Markdown/LSP/types and **66 portable production/model/UI/CLI checks**
passed: **1,062 total**. Tests belonging solely to removed features were removed
with those features; compare coverage scope, not the prior 1,257 count.
Frontend lint/types/format and desktop production assets passed. Rust formatting
and Clippy for the core crates and portable harness passed. The root lockfile
prunes 32 package entries and adds no new third-party versions. The test-only
harness adds clap so it can compile the real desktop CLI without native windows.

The subsequent Windows regression run reported **628 passed, 1 failed** in the
native QuietMark library: `visits::tests::case_is_smart_and_the_whole_path_is_the_haystack`.
Its erroneous assertion was corrected; the corrected expectation was checked
against the documented fuzzy-matching rules. The later installation screenshot
showed the Microsoft Edge WebView2 bootstrapper reporting that the runtime was
already installed. This is what prompted the custom prerequisite logic below.

For the current checkpoint, the custom template and includes were successfully
compiled with NSIS 3.11 using test payloads on Linux, the official bootstrapper's
embedded certificate identified Microsoft Corporation, and the Dioxus TOML and
workflow YAML were parsed and their relevant settings checked. The source archive
and file inventory were also checked for completeness. These checks do not replace
a real x64 Windows build: the corrected Rust suite, final installer, PowerShell
execution, native GUI, and direct Artifact download have not been re-run here.
GitHub Actions now includes a native silent install/uninstall smoke test before
uploading the setup. Run it and the BUILD-WINDOWS.md acceptance checklist before
release; use a clean test VM to verify the missing-runtime and offline cases.

## Latest changes (20 November 2026)

### History fuzzy-search regression

- `crates/quietmark/src/visits.rs`: the query `readme` is a valid, noncontiguous
  match of `/home/reader/QuietMark/docs/Guide.md` (read + M + e). The Windows test
  now expects that match, separately checks the exact-pattern `'readme` does not
  match, and tests an absent query (`zzz`). No production search behavior or
  unrelated tests were changed.

### WebView2 prerequisite and reliable Windows setup

- Dioxus CLI 0.7.10's generated bootstrapper snippet runs unconditionally after
  copying app files. `crates/quietmark/Dioxus.toml` now selects the custom NSIS
  template and disables that built-in snippet (`webview_install_mode = "Skip"`).
  This does not remove Quiet Mark's WebView2 dependency; the custom prerequisite
  is responsible for detection and installation before any app files are copied.
- `platform/windows/installer.nsi` adapts the pinned Dioxus template, retains the
  existing shortcuts, uninstaller, metadata and file-association mechanism, and
  calls `QuietMarkEnsureWebView2` as its first installation operation. The template
  source and upstream MIT notice are documented in `DIOXUS-TEMPLATE-LICENSE.txt`.
- `platform/windows/webview2.nsh` reads the documented WebView2 `pv` value under
  the Edge Update client GUID in HKLM32, HKCU32, HKLM64 and HKCU64. It requires a
  version greater than 0.0.0.0. It does not alter the installer's registry view.
  If already installed, it immediately continues with no runtime installation or
  download. Otherwise it extracts the embedded bootstrapper to the NSIS plugin
  directory, executes `/silent /install`, and rechecks the runtime, with a bounded
  polling window. A nonzero bootstrapper exit is tolerated only if a subsequent
  check detects the prerequisite. If still missing, the setup stops before copying
  Quiet Mark files and reports installation/manual recovery guidance. Uninstalling
  Quiet Mark never removes the shared runtime.
- `platform/windows/prepare-webview2.ps1` downloads the Evergreen Bootstrapper
  from Microsoft's official HTTPS link at build time and verifies valid Microsoft
  Corporation Authenticode signing before staging it. `crates/quietmark/justfile`
  runs this step before `dx bundle`; `.gitignore` excludes the generated
  `platform/windows/.webview2/` directory. No new Rust/JS dependency was introduced.
- `platform/windows/file-associations.nsh` includes the prerequisite logic and
  otherwise retains prior Markdown/text registration behavior.
- `platform/windows/test-installer.ps1` is limited to GitHub Actions runners. It
  installs silently into an isolated runner directory, checks the executable and
  uninstaller, independently verifies WebView2 via the registry, then uninstalls
  and checks WebView2 remains registered. The workflow runs this smoke test with
  a ten-minute timeout before uploading an artifact.

### Direct executable upload (no ZIP)

- `.github/workflows/bundle.yml` retains the existing test/build/binary verification
  and new installer smoke test. The final `actions/upload-artifact@v7` step uses
  `archive: false` and the existing `target/dx/quietmark/bundle/**/*-setup.exe`
  path, with `if-no-files-found: error` and seven-day retention. The action accepts
  only one file in direct mode and uses that file's name as the artifact name.
- The deliverable of GitHub Actions is a single downloadable `*-setup.exe`, not a
  zipped artifact. No portable/console output is published by the workflow; both
  local build recipes remain available.
- The source-code distribution ZIP is separate from the Windows setup artifact.
  The source ZIP contains the complete project, not a compiled executable. Use
  `just build` or the GitHub Actions bundle workflow to produce the setup EXE.

## Final identity and compatibility

All workspace package versions and the portable harness are 0.1.0. The native
Cargo package, subcrate names and directories use the quietmark namespace.
Dioxus name Quiet Mark, publisher The Author, bundle com.theauthor.quietmark,
copyright Copyright 2026 The Author. About shows both Author and Publisher.
The selected production PNG is crates/quietmark/assets/QuietMark.png, transparent
outside the navy tile. platform/windows/QuietMark.ico has seven standard sizes.
The Windows GUI/installer use that asset; no presentation number/margin remains.

Windows output paths use target/dx/quietmark. GitHub Actions produces only the
unarchived Windows setup EXE; portable and console recipes remain local-only.
The socket suffix is
com.theauthor.quietmark.sock so the original upstream app cannot take the launch.
Settings and annotations are stored in the renamed quietmark data directories;
see BUILD-WINDOWS.md for safe migration from older builds. The JS bridge and IPC
method namespace have also been renamed throughout. Original attribution
is retained in PROVENANCE.md separately from new product metadata. The default
schema identity is urn:quietmark:config:0.1.0 with a local shipped schema; no
unprovided new GitHub/homepage URL was fabricated. Original user-supplied schema
settings continue to be preserved by the existing persistence policy.

Build/acceptance: BUILD-WINDOWS.md and RELEASE-NOTES-0.1.0.md. The 1,062
host-compatible checks and production asset builds refer to the previous release
before the full internal rename. Current verification and pending native tests
are listed above; do not describe them as complete without the actual CI result.
Earlier release notes/review/checkpoint documents are historical.

## Source inventory

```text
.cargo/config.toml
.gitattributes
.github/actions/setup-toolchain/action.yml
.github/workflows/bundle.yml
.github/workflows/ci.yml
.gitignore
BUILD-WINDOWS.md
CLEANUP-REVIEW.md
Cargo.lock
Cargo.toml
DESIGN.md
PROVENANCE.md
QuietMark_Context.md
READER-CORE-NOTES.md
RELEASE-NOTES-0.1.0.md
RELEASE-NOTES-0.47.0.md
RELEASE-NOTES-0.48.0.md
RELEASE-NOTES-0.49.0.md
RELEASE-NOTES-0.50.0.md
VERSION
clippy.toml
crates/quietmark-config/Cargo.toml
crates/quietmark-config/src/atomic_write.rs
crates/quietmark-config/src/behavior.rs
crates/quietmark-config/src/color_theme.rs
crates/quietmark-config/src/directory_config.rs
crates/quietmark-config/src/font_stack.rs
crates/quietmark-config/src/full_screen_config.rs
crates/quietmark-config/src/lib.rs
crates/quietmark-config/src/persistence.rs
crates/quietmark-config/src/reading_config.rs
crates/quietmark-config/src/schema.rs
crates/quietmark-config/src/sidebar_config.rs
crates/quietmark-config/src/theme_config.rs
crates/quietmark-config/src/typography_config.rs
crates/quietmark-config/src/window_dimension.rs
crates/quietmark-config/src/window_position_config.rs
crates/quietmark-config/src/window_size_config.rs
crates/quietmark-config/src/zoom_config.rs
crates/quietmark-keybindings/Cargo.toml
crates/quietmark-keybindings/src/action.rs
crates/quietmark-keybindings/src/action_keys.rs
crates/quietmark-keybindings/src/bindings.rs
crates/quietmark-keybindings/src/codes.rs
crates/quietmark-keybindings/src/context.rs
crates/quietmark-keybindings/src/engine.rs
crates/quietmark-keybindings/src/hint.rs
crates/quietmark-keybindings/src/keymap.rs
crates/quietmark-keybindings/src/lib.rs
crates/quietmark-keybindings/src/presets.rs
crates/quietmark-keybindings/src/presets/default.toml
crates/quietmark-keybindings/src/presets/emacs.toml
crates/quietmark-keybindings/src/presets/vim.toml
crates/quietmark-keybindings/src/resolve.rs
crates/quietmark-keybindings/src/shortcut.rs
crates/quietmark-keybindings/tests/full_screen.rs
crates/quietmark-keybindings/tests/tabs.rs
crates/quietmark-lsp/Cargo.toml
crates/quietmark-lsp/src/client.rs
crates/quietmark-lsp/src/framing.rs
crates/quietmark-lsp/src/jsonrpc.rs
crates/quietmark-lsp/src/lib.rs
crates/quietmark-lsp/src/methods.rs
crates/quietmark-lsp/src/protocol.rs
crates/quietmark-lsp/src/server.rs
crates/quietmark-lsp/src/socket.rs
crates/quietmark-lsp/src/writer.rs
crates/quietmark-markdown/Cargo.toml
crates/quietmark-markdown/src/block.rs
crates/quietmark-markdown/src/engine.rs
crates/quietmark-markdown/src/engine/annotate.rs
crates/quietmark-markdown/src/engine/code.rs
crates/quietmark-markdown/src/engine/hooks.rs
crates/quietmark-markdown/src/engine/lines.rs
crates/quietmark-markdown/src/engine/links.rs
crates/quietmark-markdown/src/engine/outline.rs
crates/quietmark-markdown/src/engine/reading.rs
crates/quietmark-markdown/src/engine/source_map.rs
crates/quietmark-markdown/src/engine/video.rs
crates/quietmark-markdown/src/engine/wiki.rs
crates/quietmark-markdown/src/error.rs
crates/quietmark-markdown/src/frontmatter.rs
crates/quietmark-markdown/src/headings.rs
crates/quietmark-markdown/src/images.rs
crates/quietmark-markdown/src/lib.rs
crates/quietmark-markdown/src/line_endings.rs
crates/quietmark-markdown/src/links.rs
crates/quietmark-markdown/src/options.rs
crates/quietmark-markdown/src/post_process.rs
crates/quietmark-markdown/src/reading.rs
crates/quietmark-markdown/src/remote_media.rs
crates/quietmark-markdown/src/rewrite.rs
crates/quietmark-markdown/src/sanitize.rs
crates/quietmark-markdown/src/urls.rs
crates/quietmark-markdown/tests/blocks.rs
crates/quietmark-markdown/tests/links.rs
crates/quietmark-markdown/tests/pipeline/alerts.rs
crates/quietmark-markdown/tests/pipeline/containers.rs
crates/quietmark-markdown/tests/pipeline/errors.rs
crates/quietmark-markdown/tests/pipeline/images.rs
crates/quietmark-markdown/tests/pipeline/line_endings.rs
crates/quietmark-markdown/tests/pipeline/main.rs
crates/quietmark-markdown/tests/pipeline/options.rs
crates/quietmark-markdown/tests/pipeline/reading_profile.rs
crates/quietmark-markdown/tests/pipeline/rebased_links.rs
crates/quietmark-markdown/tests/pipeline/remote_media.rs
crates/quietmark-markdown/tests/pipeline/source_ranges.rs
crates/quietmark-markdown/tests/pipeline/tables.rs
crates/quietmark-markdown/tests/pipeline/toc.rs
crates/quietmark-markdown/tests/pipeline/video.rs
crates/quietmark-markdown/tests/pipeline/wiki_links.rs
crates/quietmark-markdown/tests/samples.rs
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@01-inline.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@02-blocks.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@03-math-and-diagrams.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@04-frontmatter.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@05-beyond-gfm.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@01-inline.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@02-blocks.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@03-math-and-diagrams.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@04-frontmatter.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@05-beyond-gfm.md.snap
crates/quietmark-types/Cargo.toml
crates/quietmark-types/src/file_open_behavior.rs
crates/quietmark-types/src/lib.rs
crates/quietmark-types/src/theme.rs
crates/quietmark/Cargo.toml
crates/quietmark/Dioxus.toml
crates/quietmark/assets/.gitignore
crates/quietmark/assets/QuietMark.png
crates/quietmark/build.rs
crates/quietmark/justfile
crates/quietmark/src/assets.rs
crates/quietmark/src/assets/frontend.rs
crates/quietmark/src/assets/images.rs
crates/quietmark/src/backlinks.rs
crates/quietmark/src/bookmarks.rs
crates/quietmark/src/cache.rs
crates/quietmark/src/cli.rs
crates/quietmark/src/components.rs
crates/quietmark/src/components/app.rs
crates/quietmark/src/components/app/capture_listener.rs
crates/quietmark/src/components/app/drag_drop_overlay.rs
crates/quietmark/src/components/app/drop_handlers.rs
crates/quietmark/src/components/app/full_screen.rs
crates/quietmark/src/components/app/goto_listener.rs
crates/quietmark/src/components/app/keybinding_engine.rs
crates/quietmark/src/components/app/listeners.rs
crates/quietmark/src/components/app/mouse_navigation.rs
crates/quietmark/src/components/app/ready_reporter.rs
crates/quietmark/src/components/app/selection_listener.rs
crates/quietmark/src/components/app/shortcut_overlay.rs
crates/quietmark/src/components/app/wheel_zoom.rs
crates/quietmark/src/components/app_menu.rs
crates/quietmark/src/components/bookmark_button.rs
crates/quietmark/src/components/content.rs
crates/quietmark/src/components/content/context_menu.rs
crates/quietmark/src/components/content/context_menu/copy_as.rs
crates/quietmark/src/components/content/context_menu/copy_code_as.rs
crates/quietmark/src/components/content/context_menu/copy_path_as.rs
crates/quietmark/src/components/content/context_menu/copy_table_as.rs
crates/quietmark/src/components/content/context_menu/data.rs
crates/quietmark/src/components/content/context_menu/highlight_ops.rs
crates/quietmark/src/components/content/context_menu/image_ops.rs
crates/quietmark/src/components/content/context_menu/source_ops.rs
crates/quietmark/src/components/content/context_menu_state.rs
crates/quietmark/src/components/content/file_error_view.rs
crates/quietmark/src/components/content/file_viewer.rs
crates/quietmark/src/components/content/file_viewer/viewer_window_bridge.rs
crates/quietmark/src/components/content/gutter.rs
crates/quietmark/src/components/content/preferences_view.rs
crates/quietmark/src/components/content/preferences_view/current_zoom.rs
crates/quietmark/src/components/content/preferences_view/form_controls.rs
crates/quietmark/src/components/content/preferences_view/form_controls/choice_row.rs
crates/quietmark/src/components/content/preferences_view/form_controls/dimension_input.rs
crates/quietmark/src/components/content/preferences_view/form_controls/directory_picker.rs
crates/quietmark/src/components/content/preferences_view/form_controls/option_cards.rs
crates/quietmark/src/components/content/preferences_view/form_controls/preference_item.rs
crates/quietmark/src/components/content/preferences_view/form_controls/reset_line.rs
crates/quietmark/src/components/content/preferences_view/form_controls/slider_input.rs
crates/quietmark/src/components/content/preferences_view/form_controls/theme_picker.rs
crates/quietmark/src/components/content/preferences_view/form_controls/toggle_row.rs
crates/quietmark/src/components/content/preferences_view/main_view.rs
crates/quietmark/src/components/content/preferences_view/tabs.rs
crates/quietmark/src/components/content/preferences_view/tabs/about_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/appearance_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/keybindings_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/markdown_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/panel_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/reading_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/startup_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/window_tab.rs
crates/quietmark/src/components/content/search_handler.rs
crates/quietmark/src/components/content/trace.rs
crates/quietmark/src/components/content/welcome_view.rs
crates/quietmark/src/components/context_menu.rs
crates/quietmark/src/components/context_menu/menu_item.rs
crates/quietmark/src/components/context_menu/position.rs
crates/quietmark/src/components/document_name.rs
crates/quietmark/src/components/find.rs
crates/quietmark/src/components/header.rs
crates/quietmark/src/components/header/breadcrumb_menu.rs
crates/quietmark/src/components/highlight_card.rs
crates/quietmark/src/components/icon.rs
crates/quietmark/src/components/image_window.rs
crates/quietmark/src/components/main_app.rs
crates/quietmark/src/components/matched.rs
crates/quietmark/src/components/math_window.rs
crates/quietmark/src/components/mermaid_window.rs
crates/quietmark/src/components/palette.rs
crates/quietmark/src/components/pinned_marks.rs
crates/quietmark/src/components/popover.rs
crates/quietmark/src/components/preferences_window.rs
crates/quietmark/src/components/preferences_window/diagnostics.js
crates/quietmark/src/components/preferences_window/diagnostics.rs
crates/quietmark/src/components/reading_time.rs
crates/quietmark/src/components/reorder.rs
crates/quietmark/src/components/sidebar.rs
crates/quietmark/src/components/sidebar/context_menu.rs
crates/quietmark/src/components/sidebar/file_explorer.rs
crates/quietmark/src/components/sidebar/links.rs
crates/quietmark/src/components/sidebar/quick_access.rs
crates/quietmark/src/components/sidebar/rail.rs
crates/quietmark/src/components/sidebar/recent.rs
crates/quietmark/src/components/sidebar/row_actions.rs
crates/quietmark/src/components/swatch_row.rs
crates/quietmark/src/components/tabs.rs
crates/quietmark/src/components/tabs/drag.rs
crates/quietmark/src/components/theme_selector.rs
crates/quietmark/src/components/user_highlights.rs
crates/quietmark/src/components/viewer_window_shell.rs
crates/quietmark/src/config.rs
crates/quietmark/src/document_link.rs
crates/quietmark/src/events.rs
crates/quietmark/src/files.rs
crates/quietmark/src/fuzzy.rs
crates/quietmark/src/highlight_color.rs
crates/quietmark/src/highlights.rs
crates/quietmark/src/highlights/card.rs
crates/quietmark/src/highlights/page.rs
crates/quietmark/src/history.rs
crates/quietmark/src/hooks.rs
crates/quietmark/src/hooks/dismiss.rs
crates/quietmark/src/hooks/icon_size.rs
crates/quietmark/src/hooks/layout_budget.rs
crates/quietmark/src/hooks/viewer_window.rs
crates/quietmark/src/ipc.rs
crates/quietmark/src/ipc/parked.rs
crates/quietmark/src/ipc/queue.rs
crates/quietmark/src/ipc/ready.rs
crates/quietmark/src/ipc/request.rs
crates/quietmark/src/ipc/state.rs
crates/quietmark/src/ipc/subscribers.rs
crates/quietmark/src/ipc/window_selection.rs
crates/quietmark/src/keybindings.rs
crates/quietmark/src/keybindings/accelerator.rs
crates/quietmark/src/keybindings/dispatcher.rs
crates/quietmark/src/keybindings/dispatcher/clipboard.rs
crates/quietmark/src/keybindings/dispatcher/contents.rs
crates/quietmark/src/keybindings/dispatcher/file.rs
crates/quietmark/src/keybindings/dispatcher/highlight.rs
crates/quietmark/src/keybindings/dispatcher/palette.rs
crates/quietmark/src/keybindings/dispatcher/panel.rs
crates/quietmark/src/keybindings/dispatcher/reveal.rs
crates/quietmark/src/keybindings/dispatcher/search.rs
crates/quietmark/src/keybindings/dispatcher/window.rs
crates/quietmark/src/lib.rs
crates/quietmark/src/link_preview.rs
crates/quietmark/src/link_target.rs
crates/quietmark/src/main.rs
crates/quietmark/src/markdown.rs
crates/quietmark/src/pinned_search.rs
crates/quietmark/src/reading_time.rs
crates/quietmark/src/roots.rs
crates/quietmark/src/scroll_anchor.rs
crates/quietmark/src/state.rs
crates/quietmark/src/state/app_state.rs
crates/quietmark/src/state/app_state/document.rs
crates/quietmark/src/state/app_state/document/access.rs
crates/quietmark/src/state/app_state/document/file_ops.rs
crates/quietmark/src/state/app_state/document/history.rs
crates/quietmark/src/state/app_state/document/model.rs
crates/quietmark/src/state/app_state/focused_panel.rs
crates/quietmark/src/state/app_state/full_screen.rs
crates/quietmark/src/state/app_state/layout.rs
crates/quietmark/src/state/app_state/sidebar.rs
crates/quietmark/src/state/app_state/sidebar_cursor.rs
crates/quietmark/src/state/app_state/tabs.rs
crates/quietmark/src/state/app_state/zoom.rs
crates/quietmark/src/state/persistence.rs
crates/quietmark/src/state/rendered_source.rs
crates/quietmark/src/tabs.rs
crates/quietmark/src/text.rs
crates/quietmark/src/theme.rs
crates/quietmark/src/utils.rs
crates/quietmark/src/utils/clipboard.rs
crates/quietmark/src/utils/data_store.rs
crates/quietmark/src/utils/file.rs
crates/quietmark/src/utils/file_operations.rs
crates/quietmark/src/utils/image.rs
crates/quietmark/src/utils/kept_index.rs
crates/quietmark/src/utils/page_runtime.rs
crates/quietmark/src/utils/paths.rs
crates/quietmark/src/utils/print.rs
crates/quietmark/src/utils/screen.rs
crates/quietmark/src/utils/source_lines.rs
crates/quietmark/src/utils/task.rs
crates/quietmark/src/utils/window_title.rs
crates/quietmark/src/visits.rs
crates/quietmark/src/watcher.rs
crates/quietmark/src/window.rs
crates/quietmark/src/window/child.rs
crates/quietmark/src/window/icon.rs
crates/quietmark/src/window/index.rs
crates/quietmark/src/window/main.rs
crates/quietmark/src/window/metrics.rs
crates/quietmark/src/window/preferences.rs
crates/quietmark/src/window/settings.rs
crates/quietmark/src/window/types.rs
crates/quietmark/strings/ui.json
frontend/.gitignore
frontend/build/balanced-light.test.ts
frontend/build/balanced-light.ts
frontend/build/preferences-diagnostics.test.ts
frontend/build/primer-themes-setup.ts
frontend/build/reading-palettes.json
frontend/build/reading-themes.test.ts
frontend/build/reading-themes.ts
frontend/build/write-if-changed.test.ts
frontend/build/write-if-changed.ts
frontend/icons.json
frontend/justfile
frontend/package.json
frontend/pnpm-lock.yaml
frontend/src/action-feedback.ts
frontend/src/api.ts
frontend/src/base-viewer-controller.ts
frontend/src/capture.test.ts
frontend/src/capture.ts
frontend/src/code-copy.test.ts
frontend/src/code-copy.ts
frontend/src/content-cursor.test.ts
frontend/src/content-cursor.ts
frontend/src/context-menu-handler.test.ts
frontend/src/context-menu-handler.ts
frontend/src/find-in-page.test.ts
frontend/src/find-in-page.ts
frontend/src/fragment-link.test.ts
frontend/src/fragment-link.ts
frontend/src/full-screen-keys.test.ts
frontend/src/html-embed-frame.ts
frontend/src/html-embed-renderer.test.ts
frontend/src/html-embed-renderer.ts
frontend/src/idle-cursor.test.ts
frontend/src/idle-cursor.ts
frontend/src/image-window-controller.ts
frontend/src/katex-auto-render.d.ts
frontend/src/keyboard-interceptor.test.ts
frontend/src/keyboard-interceptor.ts
frontend/src/libraries.ts
frontend/src/link-preview.test.ts
frontend/src/link-preview.ts
frontend/src/main.ts
frontend/src/math-renderer.ts
frontend/src/math-window-controller.ts
frontend/src/mermaid-renderer.test.ts
frontend/src/mermaid-renderer.ts
frontend/src/mermaid-window-controller.ts
frontend/src/mouse-navigation.test.ts
frontend/src/mouse-navigation.ts
frontend/src/picture-theme.ts
frontend/src/popover.test.ts
frontend/src/popover.ts
frontend/src/preview-diagram.test.ts
frontend/src/preview-diagram.ts
frontend/src/reader-escape-integration.test.ts
frontend/src/reader-hand.test.ts
frontend/src/reader-hand.ts
frontend/src/reading-position.test.ts
frontend/src/reading-position.ts
frontend/src/render-coordinator.test.ts
frontend/src/render-coordinator.ts
frontend/src/row-hover.ts
frontend/src/runtime.test.ts
frontend/src/runtime.ts
frontend/src/scroll-anchor.ts
frontend/src/scroll-controller.test.ts
frontend/src/scroll-controller.ts
frontend/src/scroll-destination.ts
frontend/src/scroll-indicator.test.ts
frontend/src/scroll-indicator.ts
frontend/src/scrollbar-reach.test.ts
frontend/src/scrollbar-reach.ts
frontend/src/source-range.test.ts
frontend/src/source-range.ts
frontend/src/special-block-rasterizer.ts
frontend/src/sticky-table-head.test.ts
frontend/src/sticky-table-head.ts
frontend/src/strings.json
frontend/src/submenu-fit.test.ts
frontend/src/submenu-fit.ts
frontend/src/syntax-highlighter.ts
frontend/src/tab-drag.test.ts
frontend/src/tab-drag.ts
frontend/src/table-utils.ts
frontend/src/text-anchor.test.ts
frontend/src/text-anchor.ts
frontend/src/text-hit-test.test.ts
frontend/src/text-hit-test.ts
frontend/src/text.test.ts
frontend/src/text.ts
frontend/src/theme-switch.ts
frontend/src/theme.test.ts
frontend/src/theme.ts
frontend/src/user-highlights.test.ts
frontend/src/user-highlights.ts
frontend/src/video-fallback.test.ts
frontend/src/video-fallback.ts
frontend/src/viewport-queue.test.ts
frontend/src/viewport-queue.ts
frontend/src/wheel-zoom.test.ts
frontend/src/wheel-zoom.ts
frontend/style/components/action-feedback.css
frontend/style/components/app.css
frontend/style/components/buttons/bookmark.css
frontend/style/components/content.css
frontend/style/components/content/code-copy.css
frontend/style/components/content/content-cursor.css
frontend/style/components/content/footnotes.css
frontend/style/components/content/frontmatter.css
frontend/style/components/content/highlights.css
frontend/style/components/content/html-embed.css
frontend/style/components/content/link-preview.css
frontend/style/components/content/margin-trace.css
frontend/style/components/content/markdown-alert.css
frontend/style/components/content/markdown-viewer.css
frontend/style/components/content/mermaid.css
frontend/style/components/content/sticky-table-head.css
frontend/style/components/content/welcome.css
frontend/style/components/contents-gutter.css
frontend/style/components/context-menu/base.css
frontend/style/components/context-menu/content.css
frontend/style/components/distraction-free.css
frontend/style/components/document-name.css
frontend/style/components/header.css
frontend/style/components/header/reading-time.css
frontend/style/components/header/theme-selector.css
frontend/style/components/highlight-card.css
frontend/style/components/icon-spacing.css
frontend/style/components/icon.css
frontend/style/components/image-window.css
frontend/style/components/left-rail.css
frontend/style/components/left-sidebar.css
frontend/style/components/left-sidebar/faces.css
frontend/style/components/left-sidebar/starred.css
frontend/style/components/matched.css
frontend/style/components/math-window.css
frontend/style/components/mermaid-window.css
frontend/style/components/palette.css
frontend/style/components/pinned-marks.css
frontend/style/components/preferences/about.css
frontend/style/components/preferences/focus.css
frontend/style/components/preferences/keybindings.css
frontend/style/components/preferences/layout.css
frontend/style/components/preferences/shared.css
frontend/style/components/preferences/slider-input.css
frontend/style/components/preferences/theme-cards.css
frontend/style/components/preferences/typography.css
frontend/style/components/row-hover.css
frontend/style/components/tabs.css
frontend/style/components/viewer-window.css
frontend/style/main.css
frontend/style/print.css
frontend/style/scrollbar.css
frontend/style/syntax.css
frontend/style/variables.css
frontend/tsconfig.json
frontend/vite-env.d.ts
frontend/vite.config.ts
frontend/vitest.config.ts
justfile
platform/windows/DIOXUS-TEMPLATE-LICENSE.txt
platform/windows/PORTABLE.txt
platform/windows/QuietMark.ico
platform/windows/dev.ps1
platform/windows/file-associations.nsh
platform/windows/install-dx.ps1
platform/windows/installer.nsi
platform/windows/make-icon.py
platform/windows/prepare-portable.ps1
platform/windows/prepare-webview2.ps1
platform/windows/test-installer.ps1
platform/windows/verify-bundle.ps1
platform/windows/webview2.nsh
rust-toolchain.toml
samples/01-inline.md
samples/02-blocks.md
samples/03-math-and-diagrams.md
samples/04-frontmatter.md
samples/05-beyond-gfm.md
samples/README.md
samples/assets/sample.svg
samples/stress.md
schemas/config.schema.json
tools/tab-model-tests/Cargo.lock
tools/tab-model-tests/Cargo.toml
tools/tab-model-tests/README.md
tools/tab-model-tests/build.rs
tools/tab-model-tests/src/current_zoom_sync_tests.rs
tools/tab-model-tests/src/desktop_contracts.rs
tools/tab-model-tests/src/lib.rs
tools/tab-model-tests/src/reading_ui.rs
tools/tab-model-tests/src/theme.rs
```
