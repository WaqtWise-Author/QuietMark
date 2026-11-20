# Quiet Mark 0.1.0 — Windows source

Author: **The Author**. Publisher: **The Author**. Native Cargo package: `quietmark`.

## Supported platform and tools

Windows 10/11 x64 with MSVC. Install Visual Studio C++ Build Tools and Windows
SDK, the pinned Rust toolchain from rust-toolchain.toml, Node 24, pnpm 10.34.4,
PowerShell 7, Just, NASM, NSIS and Dioxus CLI 0.7.10. WebView2 is required at
runtime. Use a Visual Studio developer PowerShell.

```powershell
just ci             # Format, lint, tests and Rust documentation
just build          # Desktop GUI and NSIS installer
just verify-bundle  # Verify x64/GUI subsystem, static CRT and app icon
just portable       # Optional manual staging of the verified GUI executable
just standalone     # Optional manual console-subsystem desktop launcher
```

There are no `page` or `mcp` subcommands. The optional console build still opens
files and accepts desktop launch/window options. Frontend build now emits only
the desktop bundle; external page/embed runtimes and their library bundles are
removed. Mermaid, KaTeX, highlight.js (including SQL), html2canvas and HTML code
fence rendering remain available inside the reader.

## GitHub Actions

The bundle workflow keeps its existing Windows tests and binary verification.
It builds and uploads only the Windows NSIS installer, as the
`QuietMark-Windows-x64` artifact from `target/dx/quietmark/bundle/**/*-setup.exe`.
No portable or console build or upload is performed in GitHub Actions.
The optional local recipes above remain available for manual builds.

Portable mode requires WebView2 already installed; the installer can download
it when absent. Both use normal per-user data directories. No user data is
removed by the source cleanup or advanced-feature removal.

## Reader behavior to preserve

- Maximized startup, tabs/reorder/detach and current-document reading position.
- Full Screen via its button, menus, F11 or Escape. The tooltip says Full Screen.
- Saved full-screen margins, idle cursor delay/off setting and blank-space hand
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

Run the full workflow, then open a SQL Markdown book. Check startup, file opens
in an already running process, tabs, Full Screen/Contents, text and document
copying, SQL highlighting, hand scrolling, cursor hiding, current/default zoom,
search/highlights, links and printing. Check settings and command palette have
no Lenses/AI or Changes controls. Existing config files with removed fields
should still load their normal reader settings; old removed-action shortcuts
are treated as unknown and skipped by the existing binding resolver.

The preceding release's documented host-compatible suites and production
assets were verified on Linux, not a native Windows executable/installer or GUI
session. The full internal rename has received static checks of the package
graph, source names, configuration files and JavaScript/TypeScript syntax;
rerun `just fmt`, `just test` and Windows CI to validate the renamed build.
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

