# Quiet Mark Development Guide

This guide covers local setup, build and test commands, rendering fixtures, Windows acceptance, and release packaging. The supported native release target is Windows 10/11 x64 with MSVC.

## 1. Required tools

Install the following on a Windows developer machine:

- Windows 10/11 x64, Visual Studio C++ Build Tools, and Windows SDK.
- Rust toolchain pinned by `rust-toolchain.toml`: Rust `1.99.0`, components `rustfmt` and `clippy`, target `x86_64-pc-windows-msvc`.
- Node.js 24 and pnpm `10.34.4` (the version is pinned in `frontend/package.json` and `pnpm-lock.yaml`).
- Just `1.58.0`, Dioxus CLI `0.7.10`, PowerShell 7, NASM, and NSIS.
- WebView2 Runtime. The application requires WebView2 to run; the NSIS installer can bootstrap the Evergreen runtime when it is missing and network access is available.

Use a Visual Studio developer PowerShell for native builds. Do not substitute newer unpinned tool versions when checking reproducibility.

## 2. Setup and common commands

Run commands from the repository root unless stated otherwise.

```powershell
just setup        # Install frontend dependencies from the frozen lockfile
just fmt          # Apply Rust, frontend, and portable-harness formatters
just fmt-check    # Check formatting without modifying files
just check        # Build frontend assets; run strict Clippy/lint/type checks
just test         # Run Rust, frontend, and portable-harness tests
just verify       # fmt-check + check + test
just ci           # Full verification plus Rust documentation with warnings denied
just clean        # Clean Rust and frontend build state
```

Windows build and packaging commands:

```powershell
just build          # Build frontend assets, prepare WebView2 bootstrapper, create NSIS installer
just verify-bundle  # Verify x64 GUI subsystem, static CRT, and application icon
just portable       # Optional local staging of a portable executable
just standalone     # Optional console-subsystem desktop executable
just dev            # Build desktop assets and start the Windows development launcher
```

The top-level `justfile` composes the sub-recipes in `frontend/justfile` and `crates/quietmark/justfile`. There are no `page` or `mcp` subcommands. `--open=new` explicitly requests a new maximized reader; custom reader size/position options are not part of the current launch contract.

When working only on frontend sources, these commands run from `frontend/`:

```sh
pnpm install --frozen-lockfile
pnpm run fmt
pnpm run fmt:check
pnpm run check
pnpm run test
pnpm run build
```

The package scripts are defined in `frontend/package.json`. Do not edit the lockfile by hand.

## 3. Build and asset packaging

`just frontend::assets` installs locked frontend dependencies, builds the production Vite bundle, and copies the complete output into `crates/quietmark/assets/frontend/`. The output includes `main.js`, `main.css`, generated icons/theme assets, and all lazy JavaScript chunks. Do not copy only the entry script and stylesheet.

Vite/Rolldown writes dynamic-import chunks below `chunks/`. The Rust build script (`crates/quietmark/build.rs`) discovers emitted JavaScript and CSS files recursively and generates the asset manifest used by the desktop asset protocol.

- Debug builds serve generated assets from the asset directory.
- Release builds embed compressed manifest entries in the executable.
- Release assets are decompressed on first request and retained in per-asset `OnceLock<Vec<u8>>` values for the process lifetime.
- `frontend/src/libraries.ts` coalesces in-flight library imports and caches successful loads in the JavaScript context.

The major feature libraries—highlight.js, KaTeX, Pele (Mermaid), and html2canvas—are loaded when required. This defers startup cost for features not used in a session. It does not currently evict imported JavaScript libraries or decompressed chunks after first use. Verify lazy imports in the packaged Windows executable because a successful Vite build alone does not prove that the desktop asset protocol can serve every chunk.

The main Windows outputs are:

- Executable: `target/dx/quietmark/release/windows/app/quietmark.exe`
- Installer: `target/dx/quietmark/bundle/` (the setup artifact is a `*-setup.exe`)

`just build` runs the WebView2 preparation script and Dioxus bundle command. If running `dx bundle` directly, run `platform/windows/prepare-webview2.ps1` first. The generated bootstrapper under `platform/windows/.webview2/` is not source-controlled. The NSIS installer checks for WebView2 before copying Quiet Mark files; it does not uninstall WebView2 when Quiet Mark is removed.

## 4. Test layers

### 4.1 Repository verification

`just ci` is the primary combined verification command. It runs strict Rust/frontend formatting checks, frontend lint and TypeScript, production frontend asset generation, workspace and portable-harness Clippy, Rust unit/integration tests, Rust doctests, Vitest, and Rust documentation with warnings denied. Individual recipes are available through `justfile` and the nested Justfiles.

The GitHub workflow is `.github/workflows/bundle.yml`, shown in Actions as **Quiet Mark Windows x64**. It is manually triggered with `workflow_dispatch`. It checks out the selected ref, installs pinned toolchains/dependencies, regenerates the config schema from production types, runs verification stages, builds the NSIS installer, verifies the executable, runs an installer/reader smoke test, and uploads the setup EXE only if the required gates pass. Review the generated Release Verification Summary rather than relying on one successful stage.

### 4.2 Portable contract harness

`tools/tab-model-tests/` is a host-compatible test harness, not another application or distribution target. It compiles or extracts selected production logic for document/history, scroll anchors, tabs, rendered-source/copy behavior, CLI/window creation policies, zoom, theme, Preferences controls, and selected Dioxus SSR components. Some native window IDs, WebView2 event delivery, and platform services are stand-ins. The harness helps test production logic on a host without WebView2, but does not verify native Windows GUI behavior or rendered pixels.

Run it with:

```sh
cargo test --locked --manifest-path tools/tab-model-tests/Cargo.toml
cargo clippy --locked --manifest-path tools/tab-model-tests/Cargo.toml --all-targets -- -D warnings
```

For a Linux host when the configured target needs to be explicit, add `--target x86_64-unknown-linux-gnu`. The desktop application itself remains a Windows-targeted product.

### Markdown rendering samples

The `samples/` directory contains test inputs and should be kept in the repository. Open the folder in Quiet Mark and review the files in order:

| File | Coverage |
|---|---|
| `01-inline.md` | Emphasis, code, links, images, line breaks, escapes, and raw inline HTML. |
| `02-blocks.md` | Headings, lists, quotes, code blocks, tables, footnotes, alerts, and HTML blocks. |
| `03-math-and-diagrams.md` | KaTeX, Mermaid, and punctuation/Markdown edge cases. |
| `04-frontmatter.md` | YAML frontmatter and its rendered metadata. |
| `05-beyond-gfm.md` | Extended syntax outside CommonMark/GFM and engine-specific behavior. |
| `stress.md` | A large generated Markdown document for render-time and responsiveness checks; it is deliberately not snapshot-tested. |

Interactive checks with these files open:

- Confirm the Contents list includes every heading and each entry scrolls to the correct location.
- Use Copy Path with Line on paragraphs, nested list items, blockquotes, tables, and code blocks; verify source line numbers.
- Copy a selection spanning formatted text and links as Markdown; source markers should be retained.
- Follow links between sample documents, use the back action, and test section anchors plus missing/non-Markdown targets.
- Edit an open sample file and confirm auto reload preserves the reading position.

### 4.4 Feature acceptance checks

At minimum, verify these reader contracts after a change that touches the corresponding area:

**Markdown and feature libraries**

- Open plain Markdown and confirm it does not request Mermaid, math, highlighting, or capture chunks unnecessarily.
- Open documents with code (including SQL), math, Mermaid, images, image capture/copy, and math/diagram child windows. Confirm each feature loads and renders correctly.
- Repeated use should not create duplicate concurrent imports. Test the same feature in a second reader window.
- Verify frontmatter with valid YAML mapping, invalid/non-mapping YAML, no frontmatter, different line endings, and source-line/copy behavior. Rendered HTML and consumed source lines must remain correct.
- Verify raw HTML Filter, Escape, and Allow modes. Treat Allow as trusted-content-only; check sanitization and isolated embed behavior.

**Heading divider preference**

- In Preferences → Markdown → Headings, turn the H1/H2 divider off and on.
- Only the bottom border should disappear/reappear. Heading sizes, margins, padding, IDs, Contents navigation, and scroll position should remain unchanged.
- Confirm the selection is saved after restart and reaches all already-open reader windows.
- Open an older `config.json` without `typography.showHeadingBorders`; it must default to enabled. Disable it, restart, and confirm it remains disabled.

**Find and reading behavior**

- Ctrl+F opens/refocuses Find. Typing previews matches without moving the document. Enter/Next and Shift+Enter/Previous navigate and wrap correctly.
- Pin preserves the current query and result. Clear keeps the field available and restores pinned marks; Close removes transient Find marks.
- Verify no-results behavior, keyboard focus traversal, IME composition, rapid close/reopen, tab changes, reload, and Full Screen.
- Confirm Full Screen F11/Escape behavior, Contents heading-depth filtering, cursor hiding, hand scrolling, Ctrl+wheel zoom, text selection, links, and printing.

**Tabs, windows, and Preferences**

- Launch with no file and with multiple files. New Window and Detach must start maximized. Manual restore/resize/minimize remain normal Windows actions.
- Ordinary Explorer opens should target the last visible reader and focus an existing tab for an already-open file. Explicit Duplicate Tab creates a separate view.
- Duplicate same-file tabs and verify independent scroll anchors and current zoom through switching, reorder, detach, reload, and close.
- Check that old configuration files still load. Preferences should open centered on the originating monitor, persist logical width/height only, and re-center on later creation.
- Test Light/Dark, high contrast, keyboard-only navigation, focus visibility, reduced motion, narrow windows, 125/150/200% DPI, mixed monitors, and long settings content.

**Copy, annotations, file watching, and print**

- Verify copy text/code/table/image and complete Markdown source including frontmatter.
- Verify saved places, highlights, notes, pinned searches, reading positions, and persistence after restart.
- Modify an open file and confirm reload updates the content without losing the intended reading anchor.
- Verify print output includes document content but excludes tabs, temporary chrome, and transient zoom feedback.

## 5. WebView2 and installer acceptance

On a clean Windows test machine or VM, verify:

1. If WebView2 is installed system-wide or for the current user, setup does not reinstall it.
2. If WebView2 is missing and network access is available, setup installs the runtime and then Quiet Mark.
3. If WebView2 is missing and network access is unavailable, setup reports failure before writing Quiet Mark files or registration.
4. Uninstalling Quiet Mark does not remove WebView2 or user reading data.
5. The installed application launches, opens documents, handles single-instance file handoff, loads a second document and returns to the first without stale readiness or tab state.
6. With Quiet Mark installed in a folder other than the default, setup run again offers that folder and updates the copy there. With another folder chosen, the earlier copy is removed and files of the user's own stay. With Quiet Mark open, setup asks for it to be closed before it changes anything.
7. The installer and executable pass the repository's binary checks for x64, GUI subsystem, static CRT, and application icon.

The automated workflow runs a silent installation/launch/IPC/uninstall smoke test before upload. Still perform the interactive reader acceptance checks for changes that affect native behavior, WebView2 rendering, DPI, or window management.

## 6. Performance measurement

Do not infer RAM usage from the Rust process alone. Measure the complete application process tree, including WebView2 child processes. Record at least Working Set and Private Bytes, and keep the process accounting method consistent between runs.

Use the same machine, build mode, sample files, window count, and warm/cold conditions for before/after comparison. Capture:

- cold application startup and idle baseline;
- one plain Markdown document;
- code-heavy/SQL content with highlighting;
- math and Mermaid content;
- image capture/copy;
- a large document such as `samples/stress.md`;
- multiple tabs and multiple reader windows;
- peak memory during opening/rendering and memory after closing documents/windows;
- cold and warm document-open/render timings.

Record the build commit, Windows/WebView2 version, sample, number of windows, metric, warm/cold state, and measurement interval. Do not claim a numeric improvement unless repeated runs show a comparable result. Current dynamic import and release asset caches defer feature costs but do not guarantee that loaded libraries or decompressed chunks are released after use.

## 7. Release checklist

Before distributing a new source or installer build:

- Run `just ci` successfully with the pinned toolchain.
- Confirm the generated `schemas/config.schema.json` matches the production config types.
- Build the Windows installer with `just build` and run `just verify-bundle`.
- Confirm all emitted JavaScript/CSS chunks are present in the packaged asset manifest and that lazy imports resolve from the installed executable.
- Run the relevant reader acceptance checks and installer/WebView2 smoke tests.
- Review the GitHub Actions Release Verification Summary; no required stage may be failed, cancelled, or not run.
- Keep user data intact and do not replace source/test fixtures with generated build output.
