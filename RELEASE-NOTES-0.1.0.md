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

## Latest corrections (20 November 2026)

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
