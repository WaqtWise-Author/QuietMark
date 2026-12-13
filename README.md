# Quiet Mark

Quiet Mark is a Windows desktop application for reading local Markdown documents. It is designed for long-form technical material and keeps reading, navigation, annotations, and independent document views in one focused application.

**Current source version:** `0.1.0` (`VERSION`). The source tree is not, by itself, evidence that a Windows installer has passed the release checks. See [DEVELOPMENT.md](DEVELOPMENT.md) for build, test, and Windows acceptance requirements.

## Features

- Open local Markdown files and folders, use tabs and multiple reader windows, and follow file changes.
- Navigate with heading Contents, Find in Document, local links, link previews, saved places, recent history, and the command palette.
- Render code, tables, images, footnotes, alerts, math, Mermaid diagrams, and supported extended Markdown syntax.
- Highlight and annotate documents with bookmarks, saved places, notes, pinned searches, and reading positions. These records are stored locally; the source Markdown is not rewritten.
- Use Full Screen reading, configurable typography and appearance, document zoom, copying, and printing.
- Configure Markdown behavior, including the divider below H1/H2 headings, from Preferences.

The application is local-first. Opening and reading local Markdown does not require a network connection. External links, remote media, and the first-time WebView2 installer bootstrapper may require network access.

## Build and development

The supported native build target is Windows 10/11 x64 with MSVC and WebView2 at runtime. The repository pins Rust, Node, pnpm, and Dioxus tooling. Start with:

```powershell
just setup
just ci
just build
just verify-bundle
```

`just build` creates the Windows NSIS installer. A successful source build is not a substitute for running the Windows reader and installer acceptance checks. See [DEVELOPMENT.md](DEVELOPMENT.md) for prerequisites, commands, test coverage, sample documents, and release validation.

## Project structure

- [ARCHITECTURE.md](ARCHITECTURE.md) describes the current application design, rendering pipeline, configuration, persistence, ownership boundaries, and important invariants.
- [DEVELOPMENT.md](DEVELOPMENT.md) describes local setup, build and test commands, Windows acceptance, packaging, and performance measurement.
- `crates/` contains the Rust application and supporting libraries.
- `frontend/` contains the TypeScript runtime and styles bundled into the desktop WebView.
- `samples/` contains Markdown rendering and stress-test documents; these are test inputs, not project-history documents.
- `tools/tab-model-tests/` contains a portable contract-test harness for selected production logic.

## Source acknowledgements

Quiet Mark is derived from an upstream Markdown reader. The inherited workspace identifies its original author as **Alisue** (`lambdalisue@gmail.com`) and its original publisher as **lambdalisue**, with the inherited bundle copyright **Copyright 2025 lambdalisue**. Those acknowledgements are retained here separately from Quiet Mark's product author/publisher metadata (**The Author**). Third-party component identities and notices remain governed by their respective licenses and notices.
