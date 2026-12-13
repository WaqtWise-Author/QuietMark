# Performance remediation checkpoint — 2026-12-12

## Purpose and scope

This checkpoint records the first source-level performance changes made after the Quiet Mark review. The target is to reduce unnecessary startup and document-processing costs without removing reader features or lowering rendering quality. It is not a measured benchmark report and does not claim a particular RAM reduction.

## Changes in this source tree

### 1. Lazy loading of feature libraries

`frontend/src/main.ts` no longer imports all rendering/capture libraries through the application entry. `frontend/src/libraries.ts` owns cached asynchronous loaders for:

- `highlight.js`, loaded when a visible code block needs syntax highlighting;
- `katex`, loaded when formulas need rendering;
- `pele`, loaded when Mermaid diagrams need rendering;
- `html2canvas`, loaded for image/canvas capture and math-image operations through the shared loader.

The shared loaders retain the in-flight Promise so concurrent requests for the same library share one import. The math-window image-copy path now uses the same html2canvas loader as the document capture/copy paths. On import failure, the in-flight slot is cleared so a later attempt can retry. Existing language support and rendering features are intended to remain unchanged. The math child window also dynamically imports KaTeX auto-render when it is initialized.

This changes when a library is loaded, not the feature set. The module-level references and resolved Promises retain loaded libraries for the lifetime of the relevant JavaScript context; this checkpoint does not implement an unload mechanism.

### 2. Split frontend output and serve generated chunks

`frontend/vite.config.ts` enables code splitting for dynamic imports and emits the stable entry as `main.js`, with lazy modules under `chunks/`. The bundle synchronization plugin copies the complete production output into `crates/quietmark/assets/frontend/`.

`crates/quietmark/build.rs` recursively discovers emitted JavaScript and CSS files and generates the allowlist used by `crates/quietmark/src/assets/frontend.rs`. Debug builds read generated files from disk. Release builds compress and embed every discovered asset into the executable, then decompress each file on first request. `crates/quietmark/src/assets.rs` serves only assets in the generated manifest. Main entry assets use versioned URLs; lazy chunks use `no-cache` revalidation so an older chunk is not reused by a newer executable.

The Rust package include list explicitly includes `assets/frontend/main.css`, `main.js`, `chunks/**`, and the icon sprite. The executable remains a single desktop executable; code splitting does not create separate application executables.

### 3. Borrowed Markdown body after frontmatter extraction

`crates/quietmark-markdown/src/frontmatter.rs` returns `Cow<'a, str>` for the document body. When no valid YAML frontmatter is found, it returns a borrow of the original Markdown. When valid frontmatter is removed, it returns a borrow of the remaining source slice. The rendered frontmatter HTML remains an owned `String` because it is generated output.

This avoids the previous extra owned copy of the entire Markdown string/body in this path. YAML parsing and generated HTML still allocate as required.

### 4. Metadata and documentation alignment

The crate packaging comment now describes the entry assets and generated lazy chunks rather than referring to only two files. The root README and current architecture/build/performance documents describe the new loading and embedding path. Historical release notes remain unchanged.

## Memory lifecycle caveat

In release builds, each embedded asset's decompressed bytes are stored in a `OnceLock<Vec<u8>>`. Once a lazy chunk is first requested, its decompressed bytes remain cached for the lifetime of the process. The JavaScript module is also cached by the module system and the loader references. Therefore:

- startup can avoid loading feature libraries that are not used;
- a document that uses a feature will incur the corresponding chunk/library cost;
- switching away from that document does not currently guarantee that the memory is returned;
- repeated windows/requests can reuse the same Rust-side decompressed asset within the process.

A later change to evict cached bytes or unload modules would need lifecycle design and measurement; it is not part of this checkpoint.

## Behavior and compatibility intent

No reader feature, supported language, rendering engine, user-data format, configuration schema, or third-party package version was intentionally removed or changed by this performance checkpoint. Frontmatter semantics and generated HTML are intended to remain the same. Dynamic imports preserve the existing libraries and feature entry points.

This is an implementation intent, not a substitute for feature regression tests. Validate at least: plain text Markdown, SQL and other code fences, KaTeX inline/display formulas, Mermaid diagrams, math/diagram child windows, and capture/copy image operations.

## Verification status in this environment

| Check | Result |
|---|---|
| Source diff inspection | Completed; 21 implementation files are changed in the combined performance patch and shared-loader alignment. |
| `git diff --check` | Passed. |
| TypeScript syntax-only transpilation | Passed for 16 changed TypeScript files; this checks parsing/emission only and does not resolve types or modules. |
| Cargo TOML / frontend package JSON parsing and version alignment | Passed; `VERSION`, workspace Cargo and frontend package all resolve to 0.1.0. |
| Cargo frontend asset allowlist | Passed static check for the main entry files and `chunks/**`. |
| Relative links in current Markdown documents | Passed. |
| Frontend dependency install | Not run; `frontend/node_modules` is absent. |
| `pnpm check` / full TypeScript typecheck | Not run; pnpm and the installed project type definitions are unavailable. Node 22.16.0 is present, below the documented Node 24 build requirement. A prior `tsc` attempt reported missing `@types/node` and `vite/client`. |
| Frontend Vitest and production Vite build | Not run; pnpm dependencies are unavailable. |
| Rust fmt, Clippy, unit tests and release build | Not run; Rust/Cargo are unavailable in this environment. |
| Windows GUI, WebView2 and installer smoke tests | Not run; this environment is not a Windows runner. |
| RAM / startup / render benchmarks | Not run; no before/after runtime measurements are available. |

Do not publish a release or state a numeric memory saving on the basis of this checkpoint alone. Run the complete Windows pipeline in `BUILD-WINDOWS.md`, and collect comparable before/after measurements using the same sample documents, window count, WebView process accounting, warm/cold state, and memory metric.

## Suggested benchmark matrix

Record at minimum:

1. Cold launch with Welcome only.
2. Open a small plain-text Markdown document.
3. Open a representative large SQL document without math/diagrams.
4. Open a document containing code highlighting, KaTeX and Mermaid.
5. Trigger image capture/copy.
6. Open a second reader window and repeat with both windows active.
7. Close documents/windows and observe whether memory is retained or released.

For each scenario record process-tree Private Bytes and Working Set separately, startup-to-first-render time, document-open-to-ready time, and peak memory. Keep the measurement method and OS/WebView2 versions constant between baseline and candidate builds.
