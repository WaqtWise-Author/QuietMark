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
- Bundle identifier com.theauthor.quietmark; isolate IPC from the upstream
  app. The workspace, frontend bridge and IPC method names now use QuietMark.
  User settings/history/bookmarks/notes use the renamed data paths; see
  BUILD-WINDOWS.md for migration. Source provenance is retained in PROVENANCE.md.
- Reader-only scope retains Full Screen, idle cursor, hand pan, current/default
  zoom, copying, SQL highlighting, outline/search, tabs, annotations and printing.
  Lenses/AI, MCP, HTML/Embed export and Changes/Baselines remain removed.

Previous release verification (before the complete internal rename): 388 frontend tests, 608 Rust tests/doctests and 66 portable
production/model/UI/CLI tests passed (1,062 total). Frontend lint/types/build,
Rust formatting and core/harness Clippy passed. PNG transparency, all ICO sizes,
manifest identity, workflow YAML and direct EXE upload path were checked.
For the full internal rename, static checks confirmed the dependency graph,
manifest paths, syntax of JS/TS sources and removal of the former brand name.
A native Windows EXE/installer and live GitHub Actions run were not built here.
Run Windows CI and the BUILD-WINDOWS.md acceptance checklist before release.
