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


---

# Performance and asset-loading checkpoint — 12 December 2026

This is a later source checkpoint; the 20 November historical counts above do
not describe or verify these changes.

- The common entry (`frontend/src/main.ts`) no longer eagerly imports the four
  heavy feature libraries. `frontend/src/libraries.ts` coalesces concurrent
  loads and caches highlight.js, KaTeX, Pele and html2canvas after import.
- Vite/Rolldown splits dynamic imports into `chunks/`. The bundle sync plugin
  copies the complete build output into the desktop crate's
  `assets/frontend/` directory.
- Rust `build.rs` discovers emitted JS/CSS files recursively and generates a
  manifest. Debug builds read the generated files from disk; release builds
  embed compressed copies and retain decompressed bytes in `OnceLock` caches.
- Markdown frontmatter extraction uses borrowed `Cow<str>` document slices to
  avoid an extra owned copy of the body in that path.
- No user-data schema, reader feature, or third-party dependency version was
  intentionally changed. The JavaScript libraries are still retained after
  load, and release chunks remain cached after decompression.

Frontend type/lint/tests/build, Rust formatting/Clippy/tests/build, and native
Windows/WebView2/installer checks have not been run for this checkpoint. RAM
and startup/render benchmarks have not been measured. See
`PERFORMANCE-REMEDIATION-2026-12-12.md` and the current status in
`QuietMark_Context.md` section 9.2. Do not carry forward the earlier checkpoint's
verification counts as evidence for this change.


## Heading divider preference (2026-12-13)

The Markdown Preferences > Headings group includes a toggle for the horizontal
divider Primer applies beneath H1 and H2 headings. It is stored in
`typography.showHeadingBorders` and defaults to `true`, preserving existing
rendering for configurations that do not yet contain the field. The reader
adds a scoped CSS class when disabled; rendered HTML, heading IDs, Contents,
and heading geometry are left intact.
