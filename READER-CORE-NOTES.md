> Historical reader-core checkpoint. Quiet Mark 0.1.0 identity is now integrated; see RELEASE-NOTES-0.1.0.md.

# Quiet Mark reader-core implementation checkpoint

20 November 2026. Based on the delivered v0.50.0 conservative cleanup source.
New name selected: Quiet Mark. Icon geometry and its color palette remain under
review; do not install a proposal as the final application icon yet. The final
0.1.0 identity reset awaits the selected artwork and author/publisher details.

## Removed completely from the product

- Lenses/AI: native providers, jobs, secret/key storage integrations, recipes,
  settings tab, context-menu/header controls, shortcut actions, frontend runtime
  and CSS. The shared immutable RenderedSource moved into reader state.
- MCP: the server crate, CLI entry and dependency graph. Normal IPC remains.
- HTML export/external Embed: page and frontend-export crates, CLI command,
  Vite fanout, external entry points/library bundles, embed stylesheet and
  standalone-only idle backfill. Local HTML fences in Markdown are reader
  content and remain supported.
- Changes/Baselines: snapshots, comparisons, stored baseline logic, page marks,
  heading dots, commands, key defaults, settings and frontend runtime/CSS.

Old configuration fields are accepted as unknown fields by existing serde
policy and are omitted on the next normal save. No user-data directories or
existing files on a user's machine were erased. Old advanced shortcut IDs no
longer parse as actions and use the existing unknown-binding skip behavior.

## Shared behavior protected

Full Screen and shared full-width layout, document copying, text selection,
SQL/all-language highlighting, tables, diagrams/math, link previews, bookmarks,
annotations, current/default zoom and live preferences remain. The existing
highlight and full-screen gutter CSS following the removed Changes section was
preserved byte-for-byte. No lifecycle/test helpers were deleted as dead code.

## Verification

- 388 frontend tests in 39 files passed.
- 608 Rust tests/doctests passed across config/keybindings/Markdown/LSP/types.
- 66 portable production/model/UI/CLI checks passed, including production CLI
  parsing and navigation enum/array compilation: 1,062 passing checks total.
- Frontend types/lint/format and the desktop production build passed.
- Rust formatting, core Clippy and portable-harness Clippy passed.
- Cargo lock changes prune removed dependencies; no third-party versions were
  upgraded for this task. Tests solely for deleted features were removed with
  those features; the previous 1,257 count is not this checkpoint's test count.

No native Windows EXE/installer, GUI or PowerShell execution is claimed. Run
Windows CI and the BUILD-WINDOWS.md acceptance checklist before release.
