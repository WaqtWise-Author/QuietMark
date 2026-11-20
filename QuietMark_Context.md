# Quiet Mark — Project Context

Current source is **Quiet Mark v0.1.0**, updated 20 November 2026. Author and
Publisher are both **The Author**, exactly as requested. The selected icon is
the navy/champagne/ivory closed-Q and open book; production PNG/ICO assets are
integrated. Native package/executable is quietmark/quietmark.exe and the direct
portable artifact is QuietMark.exe. See RELEASE-NOTES-0.1.0.md.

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
   arto-lsp/IPC: the desktop needs single-instance file handoff, readiness and
   normal window coordination. A retained local IPC method is not an MCP server.
3. HTML export/external Embed: arto-page and arto-frontend crates, CLI command,
   page/embed entry points, separate library bundles, external embed stylesheet,
   scoped stylesheet build plugin and standalone idle backfill. Desktop Vite
   now builds main.js/main.css/sprite only. Local HTML code fences remain reader
   content; KaTeX, Mermaid and image/diagram capture are still supported.
4. Changes/Baselines: stored-version comparison logic, snapshots, UI/settings,
   gutter marks/counts and heading dots, actions/default keys and frontend
   runtime/CSS. No user-data directories were deleted. Historical files on an
   existing Windows installation are not erased by source changes.

## Architecture and shared contracts

- Remaining workspace crates: quietmark (native Windows app), arto-config,
  arto-keybindings, arto-lsp, arto-markdown and arto-types. The native package is quietmark; support crate names are stable internal aliases. Rust toolchain 1.99.0,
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

**388 frontend tests in 39 files**, **608 Rust tests/doctests** across config,
keybindings/Markdown/LSP/types and **66 portable production/model/UI/CLI checks**
passed: **1,062 total**. Tests belonging solely to removed features were removed
with those features; compare coverage scope, not the prior 1,257 count.
Frontend lint/types/format and desktop production assets passed. Rust formatting
and Clippy for the core crates and portable harness passed. The root lockfile
prunes 32 package entries and adds no new third-party versions. The test-only
harness adds clap so it can compile the real desktop CLI without native windows.

No native Windows EXE/installer, Windows GUI or PowerShell execution is claimed.
Run Windows CI and BUILD-WINDOWS.md acceptance checks before release. Actual
mouse geometry/pixels and system integration still require native verification.

## Final identity and compatibility

All workspace package versions and the portable harness are 0.1.0. The native
Cargo package is quietmark; subcrate/directory names retain internal arto aliases.
Dioxus name Quiet Mark, publisher The Author, bundle com.theauthor.quietmark,
copyright Copyright 2026 The Author. About shows both Author and Publisher.
The selected production PNG is crates/arto/assets/QuietMark.png, transparent
outside the navy tile. platform/windows/QuietMark.ico has seven standard sizes.
The Windows GUI/installer use that asset; no presentation number/margin remains.

Windows output paths use target/dx/quietmark, with direct portable QuietMark.exe
and QuietMark installer/console artifact names. The socket suffix is
com.theauthor.quietmark.sock so an old Arto process cannot take the launch.
Existing arto data directories are retained to preserve settings and annotations;
JS bridge/protocol names remain stable internal contracts. Original attribution
is retained in PROVENANCE.md separately from new product metadata. The default
schema identity is urn:quietmark:config:0.1.0 with a local shipped schema; no
unprovided new GitHub/homepage URL was fabricated. Original user-supplied schema
settings continue to be preserved by the existing persistence policy.

Build/acceptance: BUILD-WINDOWS.md and RELEASE-NOTES-0.1.0.md. Native Windows
build/run and live GitHub Actions remain unverified on this Linux host. All
1,062 host-compatible checks and production asset builds passed after rebranding.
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
crates/arto-config/Cargo.toml
crates/arto-config/src/atomic_write.rs
crates/arto-config/src/behavior.rs
crates/arto-config/src/color_theme.rs
crates/arto-config/src/directory_config.rs
crates/arto-config/src/font_stack.rs
crates/arto-config/src/full_screen_config.rs
crates/arto-config/src/lib.rs
crates/arto-config/src/persistence.rs
crates/arto-config/src/reading_config.rs
crates/arto-config/src/schema.rs
crates/arto-config/src/sidebar_config.rs
crates/arto-config/src/theme_config.rs
crates/arto-config/src/typography_config.rs
crates/arto-config/src/window_dimension.rs
crates/arto-config/src/window_position_config.rs
crates/arto-config/src/window_size_config.rs
crates/arto-config/src/zoom_config.rs
crates/arto-keybindings/Cargo.toml
crates/arto-keybindings/src/action.rs
crates/arto-keybindings/src/action_keys.rs
crates/arto-keybindings/src/bindings.rs
crates/arto-keybindings/src/codes.rs
crates/arto-keybindings/src/context.rs
crates/arto-keybindings/src/engine.rs
crates/arto-keybindings/src/hint.rs
crates/arto-keybindings/src/keymap.rs
crates/arto-keybindings/src/lib.rs
crates/arto-keybindings/src/presets.rs
crates/arto-keybindings/src/presets/default.toml
crates/arto-keybindings/src/presets/emacs.toml
crates/arto-keybindings/src/presets/vim.toml
crates/arto-keybindings/src/resolve.rs
crates/arto-keybindings/src/shortcut.rs
crates/arto-keybindings/tests/full_screen.rs
crates/arto-keybindings/tests/tabs.rs
crates/arto-lsp/Cargo.toml
crates/arto-lsp/src/client.rs
crates/arto-lsp/src/framing.rs
crates/arto-lsp/src/jsonrpc.rs
crates/arto-lsp/src/lib.rs
crates/arto-lsp/src/methods.rs
crates/arto-lsp/src/protocol.rs
crates/arto-lsp/src/server.rs
crates/arto-lsp/src/socket.rs
crates/arto-lsp/src/writer.rs
crates/arto-markdown/Cargo.toml
crates/arto-markdown/src/block.rs
crates/arto-markdown/src/engine.rs
crates/arto-markdown/src/engine/annotate.rs
crates/arto-markdown/src/engine/code.rs
crates/arto-markdown/src/engine/hooks.rs
crates/arto-markdown/src/engine/lines.rs
crates/arto-markdown/src/engine/links.rs
crates/arto-markdown/src/engine/outline.rs
crates/arto-markdown/src/engine/reading.rs
crates/arto-markdown/src/engine/source_map.rs
crates/arto-markdown/src/engine/video.rs
crates/arto-markdown/src/engine/wiki.rs
crates/arto-markdown/src/error.rs
crates/arto-markdown/src/frontmatter.rs
crates/arto-markdown/src/headings.rs
crates/arto-markdown/src/images.rs
crates/arto-markdown/src/lib.rs
crates/arto-markdown/src/line_endings.rs
crates/arto-markdown/src/links.rs
crates/arto-markdown/src/options.rs
crates/arto-markdown/src/post_process.rs
crates/arto-markdown/src/reading.rs
crates/arto-markdown/src/remote_media.rs
crates/arto-markdown/src/rewrite.rs
crates/arto-markdown/src/sanitize.rs
crates/arto-markdown/src/urls.rs
crates/arto-markdown/tests/blocks.rs
crates/arto-markdown/tests/links.rs
crates/arto-markdown/tests/pipeline/alerts.rs
crates/arto-markdown/tests/pipeline/containers.rs
crates/arto-markdown/tests/pipeline/errors.rs
crates/arto-markdown/tests/pipeline/images.rs
crates/arto-markdown/tests/pipeline/line_endings.rs
crates/arto-markdown/tests/pipeline/main.rs
crates/arto-markdown/tests/pipeline/options.rs
crates/arto-markdown/tests/pipeline/reading_profile.rs
crates/arto-markdown/tests/pipeline/rebased_links.rs
crates/arto-markdown/tests/pipeline/remote_media.rs
crates/arto-markdown/tests/pipeline/source_ranges.rs
crates/arto-markdown/tests/pipeline/tables.rs
crates/arto-markdown/tests/pipeline/toc.rs
crates/arto-markdown/tests/pipeline/video.rs
crates/arto-markdown/tests/pipeline/wiki_links.rs
crates/arto-markdown/tests/samples.rs
crates/arto-markdown/tests/snapshots/samples__samples_headings_as_before@01-inline.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_headings_as_before@02-blocks.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_headings_as_before@03-math-and-diagrams.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_headings_as_before@04-frontmatter.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_headings_as_before@05-beyond-gfm.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_render_as_before@01-inline.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_render_as_before@02-blocks.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_render_as_before@03-math-and-diagrams.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_render_as_before@04-frontmatter.md.snap
crates/arto-markdown/tests/snapshots/samples__samples_render_as_before@05-beyond-gfm.md.snap
crates/arto-types/Cargo.toml
crates/arto-types/src/file_open_behavior.rs
crates/arto-types/src/lib.rs
crates/arto-types/src/theme.rs
crates/arto/Cargo.toml
crates/arto/Dioxus.toml
crates/arto/assets/.gitignore
crates/arto/assets/QuietMark.png
crates/arto/build.rs
crates/arto/justfile
crates/arto/src/assets.rs
crates/arto/src/assets/frontend.rs
crates/arto/src/assets/images.rs
crates/arto/src/backlinks.rs
crates/arto/src/bookmarks.rs
crates/arto/src/cache.rs
crates/arto/src/cli.rs
crates/arto/src/components.rs
crates/arto/src/components/app.rs
crates/arto/src/components/app/capture_listener.rs
crates/arto/src/components/app/drag_drop_overlay.rs
crates/arto/src/components/app/drop_handlers.rs
crates/arto/src/components/app/full_screen.rs
crates/arto/src/components/app/goto_listener.rs
crates/arto/src/components/app/keybinding_engine.rs
crates/arto/src/components/app/listeners.rs
crates/arto/src/components/app/mouse_navigation.rs
crates/arto/src/components/app/ready_reporter.rs
crates/arto/src/components/app/selection_listener.rs
crates/arto/src/components/app/shortcut_overlay.rs
crates/arto/src/components/app/wheel_zoom.rs
crates/arto/src/components/app_menu.rs
crates/arto/src/components/bookmark_button.rs
crates/arto/src/components/content.rs
crates/arto/src/components/content/context_menu.rs
crates/arto/src/components/content/context_menu/copy_as.rs
crates/arto/src/components/content/context_menu/copy_code_as.rs
crates/arto/src/components/content/context_menu/copy_path_as.rs
crates/arto/src/components/content/context_menu/copy_table_as.rs
crates/arto/src/components/content/context_menu/data.rs
crates/arto/src/components/content/context_menu/highlight_ops.rs
crates/arto/src/components/content/context_menu/image_ops.rs
crates/arto/src/components/content/context_menu/source_ops.rs
crates/arto/src/components/content/context_menu_state.rs
crates/arto/src/components/content/file_error_view.rs
crates/arto/src/components/content/file_viewer.rs
crates/arto/src/components/content/file_viewer/viewer_window_bridge.rs
crates/arto/src/components/content/gutter.rs
crates/arto/src/components/content/preferences_view.rs
crates/arto/src/components/content/preferences_view/current_zoom.rs
crates/arto/src/components/content/preferences_view/form_controls.rs
crates/arto/src/components/content/preferences_view/form_controls/choice_row.rs
crates/arto/src/components/content/preferences_view/form_controls/dimension_input.rs
crates/arto/src/components/content/preferences_view/form_controls/directory_picker.rs
crates/arto/src/components/content/preferences_view/form_controls/option_cards.rs
crates/arto/src/components/content/preferences_view/form_controls/preference_item.rs
crates/arto/src/components/content/preferences_view/form_controls/reset_line.rs
crates/arto/src/components/content/preferences_view/form_controls/slider_input.rs
crates/arto/src/components/content/preferences_view/form_controls/theme_picker.rs
crates/arto/src/components/content/preferences_view/form_controls/toggle_row.rs
crates/arto/src/components/content/preferences_view/main_view.rs
crates/arto/src/components/content/preferences_view/tabs.rs
crates/arto/src/components/content/preferences_view/tabs/about_tab.rs
crates/arto/src/components/content/preferences_view/tabs/appearance_tab.rs
crates/arto/src/components/content/preferences_view/tabs/keybindings_tab.rs
crates/arto/src/components/content/preferences_view/tabs/markdown_tab.rs
crates/arto/src/components/content/preferences_view/tabs/panel_tab.rs
crates/arto/src/components/content/preferences_view/tabs/reading_tab.rs
crates/arto/src/components/content/preferences_view/tabs/startup_tab.rs
crates/arto/src/components/content/preferences_view/tabs/window_tab.rs
crates/arto/src/components/content/search_handler.rs
crates/arto/src/components/content/trace.rs
crates/arto/src/components/content/welcome_view.rs
crates/arto/src/components/context_menu.rs
crates/arto/src/components/context_menu/menu_item.rs
crates/arto/src/components/context_menu/position.rs
crates/arto/src/components/document_name.rs
crates/arto/src/components/find.rs
crates/arto/src/components/header.rs
crates/arto/src/components/header/breadcrumb_menu.rs
crates/arto/src/components/highlight_card.rs
crates/arto/src/components/icon.rs
crates/arto/src/components/image_window.rs
crates/arto/src/components/main_app.rs
crates/arto/src/components/matched.rs
crates/arto/src/components/math_window.rs
crates/arto/src/components/mermaid_window.rs
crates/arto/src/components/palette.rs
crates/arto/src/components/pinned_marks.rs
crates/arto/src/components/popover.rs
crates/arto/src/components/preferences_window.rs
crates/arto/src/components/preferences_window/diagnostics.js
crates/arto/src/components/preferences_window/diagnostics.rs
crates/arto/src/components/reading_time.rs
crates/arto/src/components/reorder.rs
crates/arto/src/components/sidebar.rs
crates/arto/src/components/sidebar/context_menu.rs
crates/arto/src/components/sidebar/file_explorer.rs
crates/arto/src/components/sidebar/links.rs
crates/arto/src/components/sidebar/quick_access.rs
crates/arto/src/components/sidebar/rail.rs
crates/arto/src/components/sidebar/recent.rs
crates/arto/src/components/sidebar/row_actions.rs
crates/arto/src/components/swatch_row.rs
crates/arto/src/components/tabs.rs
crates/arto/src/components/tabs/drag.rs
crates/arto/src/components/theme_selector.rs
crates/arto/src/components/user_highlights.rs
crates/arto/src/components/viewer_window_shell.rs
crates/arto/src/config.rs
crates/arto/src/document_link.rs
crates/arto/src/events.rs
crates/arto/src/files.rs
crates/arto/src/fuzzy.rs
crates/arto/src/highlight_color.rs
crates/arto/src/highlights.rs
crates/arto/src/highlights/card.rs
crates/arto/src/highlights/page.rs
crates/arto/src/history.rs
crates/arto/src/hooks.rs
crates/arto/src/hooks/dismiss.rs
crates/arto/src/hooks/icon_size.rs
crates/arto/src/hooks/layout_budget.rs
crates/arto/src/hooks/viewer_window.rs
crates/arto/src/ipc.rs
crates/arto/src/ipc/parked.rs
crates/arto/src/ipc/queue.rs
crates/arto/src/ipc/ready.rs
crates/arto/src/ipc/request.rs
crates/arto/src/ipc/state.rs
crates/arto/src/ipc/subscribers.rs
crates/arto/src/ipc/window_selection.rs
crates/arto/src/keybindings.rs
crates/arto/src/keybindings/accelerator.rs
crates/arto/src/keybindings/dispatcher.rs
crates/arto/src/keybindings/dispatcher/clipboard.rs
crates/arto/src/keybindings/dispatcher/contents.rs
crates/arto/src/keybindings/dispatcher/file.rs
crates/arto/src/keybindings/dispatcher/highlight.rs
crates/arto/src/keybindings/dispatcher/palette.rs
crates/arto/src/keybindings/dispatcher/panel.rs
crates/arto/src/keybindings/dispatcher/reveal.rs
crates/arto/src/keybindings/dispatcher/search.rs
crates/arto/src/keybindings/dispatcher/window.rs
crates/arto/src/lib.rs
crates/arto/src/link_preview.rs
crates/arto/src/link_target.rs
crates/arto/src/main.rs
crates/arto/src/markdown.rs
crates/arto/src/pinned_search.rs
crates/arto/src/reading_time.rs
crates/arto/src/roots.rs
crates/arto/src/scroll_anchor.rs
crates/arto/src/state.rs
crates/arto/src/state/app_state.rs
crates/arto/src/state/app_state/document.rs
crates/arto/src/state/app_state/document/access.rs
crates/arto/src/state/app_state/document/file_ops.rs
crates/arto/src/state/app_state/document/history.rs
crates/arto/src/state/app_state/document/model.rs
crates/arto/src/state/app_state/focused_panel.rs
crates/arto/src/state/app_state/full_screen.rs
crates/arto/src/state/app_state/layout.rs
crates/arto/src/state/app_state/sidebar.rs
crates/arto/src/state/app_state/sidebar_cursor.rs
crates/arto/src/state/app_state/tabs.rs
crates/arto/src/state/app_state/zoom.rs
crates/arto/src/state/persistence.rs
crates/arto/src/state/rendered_source.rs
crates/arto/src/tabs.rs
crates/arto/src/text.rs
crates/arto/src/theme.rs
crates/arto/src/utils.rs
crates/arto/src/utils/clipboard.rs
crates/arto/src/utils/data_store.rs
crates/arto/src/utils/file.rs
crates/arto/src/utils/file_operations.rs
crates/arto/src/utils/image.rs
crates/arto/src/utils/kept_index.rs
crates/arto/src/utils/page_runtime.rs
crates/arto/src/utils/paths.rs
crates/arto/src/utils/print.rs
crates/arto/src/utils/screen.rs
crates/arto/src/utils/source_lines.rs
crates/arto/src/utils/task.rs
crates/arto/src/utils/window_title.rs
crates/arto/src/visits.rs
crates/arto/src/watcher.rs
crates/arto/src/window.rs
crates/arto/src/window/child.rs
crates/arto/src/window/icon.rs
crates/arto/src/window/index.rs
crates/arto/src/window/main.rs
crates/arto/src/window/metrics.rs
crates/arto/src/window/preferences.rs
crates/arto/src/window/settings.rs
crates/arto/src/window/types.rs
crates/arto/strings/ui.json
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
platform/windows/PORTABLE.txt
platform/windows/QuietMark.ico
platform/windows/dev.ps1
platform/windows/file-associations.nsh
platform/windows/install-dx.ps1
platform/windows/make-icon.py
platform/windows/prepare-portable.ps1
platform/windows/verify-bundle.ps1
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
