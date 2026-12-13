# Quiet Mark

Quiet Mark is a Windows desktop application for reading local Markdown documents. It is designed for long-form technical material and keeps reading, navigation, annotations, and document views in one focused application.

**Current source version:** `0.1.0` (`VERSION`). The current source tree is not a claim that a release installer has passed the Windows acceptance gates; see [BUILD-WINDOWS.md](BUILD-WINDOWS.md) and [QuietMark_Context.md](QuietMark_Context.md#9-current-verification-status-and-acceptance-criteria).

## Features

- Local Markdown files and folders, tabs, multiple reader windows, and file watching.
- Headings and Contents, Find in Document, local links, link previews, and document navigation.
- Code highlighting, including SQL; tables, images, KaTeX math, and Mermaid diagrams.
- Bookmarks, saved places, reading positions, highlights, notes, and pinned searches.
- Full Screen, reading zoom, copy controls, printing, and configurable appearance, including the divider beneath H1/H2 headings.

The application is local-first. Opening and reading local Markdown does not require a network connection; external links and remote media may.

## Build from source

The supported native build is Windows 10/11 x64 with MSVC. Install the pinned Rust toolchain, Windows SDK / C++ Build Tools, Node 24, pnpm `10.34.4`, Just, NASM, NSIS, Dioxus CLI `0.7.10`, and PowerShell 7. WebView2 is required at runtime. Follow [BUILD-WINDOWS.md](BUILD-WINDOWS.md) for the full environment and release acceptance process.

From a Windows developer PowerShell:

```powershell
just setup
just ci
just build
just verify-bundle
```

`just build` produces the Windows NSIS installer. Do not treat a successful frontend build or Rust compilation by itself as proof that the installed Windows application has passed the reader and installer smoke tests.

## Frontend asset and performance architecture

The reader's base JavaScript initializes the common desktop runtime and interaction controllers. The heavier feature libraries—highlight.js, KaTeX, Pele (Mermaid rendering), and html2canvas—are imported dynamically by the features that need them. The shared `libraries.ts` loaders cache in-flight and successful loads; the math child window also loads KaTeX auto-render on demand. Vite/Rolldown emits separate chunks under `assets/frontend/chunks/`; the desktop asset protocol serves those chunks to the WebView.

The frontend build copies its complete output into `crates/quietmark/assets/frontend/`. The Rust build script generates an asset manifest from emitted JavaScript and CSS files. Debug builds read those files from disk; release builds embed compressed copies in the executable and decompress each file on first request. Decompressed release assets are retained in process-wide `OnceLock` values for reuse, so lazy loading defers their memory cost but does not currently promise to release a library after first use.

Markdown frontmatter extraction uses borrowed text (`Cow`) where possible, avoiding a full-body `String` copy when no frontmatter is present and avoiding a second owned copy of the document body when frontmatter is removed. These are source-level optimizations; no numeric RAM reduction is claimed until measured against a defined workload.

## Project documentation

- [Project context and current verification status](QuietMark_Context.md)
- [Windows build and release checklist](BUILD-WINDOWS.md)
- [Interface and design contracts](DESIGN.md)
- [Performance remediation record](PERFORMANCE-REMEDIATION-2026-12-12.md)
- [H1/H2 divider preference change record](HEADING-DIVIDER-PREFERENCE-2026-12-13.md)
- [Historical cleanup review and current addendum](CLEANUP-REVIEW.md)
- [Reader-core implementation notes](READER-CORE-NOTES.md)
- [Source provenance](PROVENANCE.md)

Historical release notes and dated remediation/review documents are retained as records of their respective checkpoints. Consult the current Context and Build documents for the active architecture and verification state.
