# Quiet Mark Architecture

This document describes the current source tree. It is a maintenance reference, not a change log. Implementation details are ultimately defined by the Rust and frontend source, Cargo manifests, `frontend/package.json`, lockfiles, and `schemas/config.schema.json`.

## 1. Product and platform

Quiet Mark is a local-first Windows desktop Markdown reader. The public application name is **Quiet Mark**; the source version is `0.1.0`. The native package and executable are `quietmark` and `quietmark.exe`; the bundle identifier is `com.theauthor.quietmark`. The supported native target is Windows 10/11 x64 with MSVC. The desktop UI is built with Dioxus and hosted in WebView2. WebView2 is required at runtime.

Application identity and packaged assets are defined in `crates/quietmark/Dioxus.toml`, `crates/quietmark/Cargo.toml`, `VERSION`, `crates/quietmark/assets/`, and `platform/windows/`.

## 2. Reader capabilities

The reader opens local Markdown files and folders through the app, file picker, drag/drop, and supported Windows file associations. It supports tabs, multiple reader windows, file watching and reload, source-line navigation, and independent document views.

Rendered content includes headings and heading IDs, paragraphs, lists, blockquotes, tables, footnotes, alerts, code fences, images, local and external links, frontmatter, math, Mermaid diagrams, and supported extended Markdown features such as wiki links, definition lists, heading attributes, superscript/subscript, smart punctuation, and URL autolinking. Code highlighting is provided by highlight.js, including SQL. KaTeX renders formulas; Pele renders Mermaid diagrams. HTML figure/embed content is isolated in script-free frames. Raw HTML behavior is configurable as Filter, Escape, or Allow; Allow is intended only for trusted documents.

Reading and navigation features include:

- Heading Contents and document-level Find.
- File explorer, saved places, recent history, fuzzy-search command palette, local-link navigation, link previews, and backlinks.
- Bookmarks, highlights, notes, pinned searches, and reading positions.
- Copy text, code, tables, images, selections, and the complete original Markdown source (including syntax and frontmatter).
- Math/diagram/image child windows, image capture/copy, and document-focused printing.

The reader does not rewrite source Markdown when the user adds reading annotations.

## 3. Core interaction contracts

### 3.1 Reader windows and tabs

New reader windows start maximized. Ordinary file opens target the last focused visible reader where possible. A new file opens a tab; opening a file already present in the target reader normally focuses its existing tab. Explicit New Window and Duplicate Tab are separate operations.

Tabs can be opened, switched, closed, reordered, and detached. The Plus button remains outside the horizontally scrolling strip. Keyboard navigation includes arrows, Home/End, close controls, and the context-menu key/Shift+F10. Escape cancels an active tab drag. A detached tab is removed from its source only after its destination has mounted successfully. A transferring tab is not a navigation or duplication target.

Same-file tabs are distinct views. Their scroll position and current zoom must remain independent. Source file identity and view/reload generations protect against stale load, scroll, zoom, readiness, and annotation callbacks being applied to a later tab. Do not assume the complete tab set persists across process restarts or that a dragged tab can be transferred into an existing window unless the implementation explicitly adds that behavior.

### 3.2 Find in Document

Find is literal and case-insensitive in its existing rendered-text scope. Typing previews matches without scrolling; the first Enter selects the first match, later Enter/Next/F3 advances with wraparound, and Shift+Enter/Previous/Shift+F3 moves backward with wraparound. The result status displays the current one-based match and total, or `No results`. Pin explicitly saves a nonempty pattern without clearing the query or moving the current result. Clear removes transient marks and restores overlapping pinned marks while keeping the field available; Close removes transient marks. Tab/Shift+Tab use normal focus traversal.

Find does not search across separate formatting text nodes, inside fenced code blocks, rendered math, Mermaid diagrams, or isolated embedded frames. Match Case, Whole Word, expanded cross-format matching, and per-tab query restoration are not part of the current contract. Full Screen Escape retains priority and exits Full Screen before ordinary Find dismissal.

### 3.3 Full Screen, scrolling, and zoom

F11 enters or exits distraction-free Full Screen; Escape exits it, subject to an active hand-scroll cancellation. Full Screen is separate from maximization and from Full Width Content. It temporarily hides ordinary reader chrome while retaining document scrolling, links, zoom, and explicitly requested Find/Contents surfaces. Its margins, cursor hide/delay behavior, and maximum Contents heading depth are configurable.

In Full Screen, primary-button dragging over blank rendered space pans vertically. Text hit-testing preserves selection, links, controls, code, tables, and media behavior. Pointer capture and cancellation conditions prevent a pan from surviving release, blur, document replacement, overlays, or leaving Full Screen.

Ctrl+vertical-wheel changes the active document's current zoom in normal and Full Screen reading. The range is 0.5–5.0 in 0.1 steps. Small wheel deltas accumulate; view identity guards against late events changing a newly selected tab. The temporary percentage indicator is not document content and is excluded from printing. There is no separate default zoom: the last one used is what the next window starts at.

## 4. Preferences and configuration

The typed persisted configuration is owned by `quietmark-config` and the production schema at `schemas/config.schema.json`. The schema identifier is `urn:quietmark:config:0.1.0`. `config.json` stores application settings; `keys.toml` stores keyboard preset and user overrides.

Preferences has one shared draft configuration for its main panes and saves changed configuration files through the app's persistence path. Settings changes that affect open readers are broadcast to those windows. Malformed configuration preserves the last good in-memory value, or falls back to defaults on first launch; save failures are reported. Missing fields and sections receive their typed defaults. Unknown keys are tolerated by runtime deserialization; the schema describes supported fields.

The main Preferences areas are Appearance, Reading, Markdown, Panel, Keybindings, and About. Relevant current settings include:

| Area | Settings and behavior |
|---|---|
| Appearance | Interface icon enlargement, and the page theme for light mode and for dark mode. |
| Reading | Current zoom, reading-time estimate, document measure, line height, font family/size, Full Screen margins, cursor hiding/delay, and maximum Contents heading level. |
| Markdown | Markdown extensions, heading permalinks, H1/H2 divider visibility, and raw HTML handling. |
| Panel | Current panel zoom, pin/peek/open behavior, minimum content width, and recent trace. |
| Keybindings | Preset and action-binding overrides. |

There are no launch settings. The app always opens on its last state — mode, content zoom, panel width, zoom, pin and file visibility, and folder — and a further window takes its state from the last focused one. Open documents are not reopened. Configuration files that still hold the earlier `startup`, `directory`, and default-value keys load normally; those keys are ignored.

### 4.1 Typography and heading dividers

Typography defaults are a 60 em reading measure, 1.5 line height, 16 px base font size, and Sans font family. Measure is normalized to 30–100 em; line height to 1.2–2.2 in 0.05 steps; font size to 12–24 px. Font size is independent of zoom and does not scale images or diagrams.

`typography.showHeadingBorders` controls the default Primer bottom divider beneath Markdown H1 and H2 headings. It defaults to `true`, preserving the previous appearance for older configurations that do not contain the field. Disabling it changes only the H1/H2 CSS border; it must not change parsed HTML, heading IDs, heading size/spacing, Contents navigation, or scroll position. The preference is shared by open reader windows and persists with the rest of the typography configuration.

### 4.2 Theme and interface design

Two themes are on screen at once. The interface is always Beam, light or dark, named by `data-theme` on `<html>`. The document has its own, named by `data-page-theme` on `<html>` and carried as `data-theme` by the elements marked `data-page`: the reading area, link previews, the media viewers' canvas, and the typography sample. One toolbar button switches between light and dark mode; it opens no menu.

The page themes are Beam Light, Light default, Light Balanced Contrast, Light high contrast, Beam Dark, Dark default, Dark Balanced Contrast, and Dark high contrast. One is chosen for each mode; a saved theme that no longer exists loads as the default of its mode. Beam's colours are in `frontend/build/reading-palettes.json`, the balanced themes are worked out in `frontend/build/balanced.ts`, and the rest come from Primer. The `--beam-*` tokens are defined by Beam alone, so inside a page set in another theme they are still the interface's. Dark Beam keeps its violet for the menus and panels; the ground and the page are near black.

The interface is set in Red Hat Text, Display, and Mono (SIL Open Font License), bundled as part of the stylesheet. Arabic and other scripts fall back to the system's face.

Windows have no system title bar. `components/window_bar.rs` draws the bar and its buttons, `style/components/window-bar.css` makes its empty area draggable, and `window/chrome.rs` removes the native decorations while keeping the shadow and resize borders.

Semantic roles own colors; components should consume shared variables rather than invent fixed colors. Supporting text uses the shared secondary text role at full opacity. Preserve visible focus styling, forced-colors scrollbar behavior, reduced-motion policy, keyboard access, and stable control geometry. The interface is English-only; document content, paths, symbols, math, and code remain UTF-8.

## 5. Runtime architecture

### 5.1 Rust workspace

| Crate | Responsibility |
|---|---|
| `crates/quietmark` | Native desktop application, Dioxus components, app state, windows, local stores, IPC integration, shortcuts, and OS services. |
| `crates/quietmark-config` | Typed configuration, defaults, validation, schema generation, themes, and settings persistence. |
| `crates/quietmark-keybindings` | Actions, presets, binding resolution, and context-aware keyboard engine. |
| `crates/quietmark-lsp` | Local IPC transport, framing, requests, methods, and readiness coordination. |
| `crates/quietmark-markdown` | Markdown parsing/rendering, headings, source ranges, links, media, and raw HTML handling. |
| `crates/quietmark-types` | Shared application types such as theme and file-open behavior. |

`state/app_state.rs` owns central reactive reader state with focused modules for tabs, document/history, zoom, Full Screen, layout, and sidebar. `FileViewer` coordinates file loading, file watching, render profile/generation, highlights, link previews, and Find reapplication. `state/rendered_source.rs` defines the immutable rendered source identity (source, path, and generation) used by source copying and highlight work.

The Markdown engine owns parsing, source mapping, and heading IDs. Frontend controllers own DOM interaction, scroll anchoring, render coordination, text hit-testing, and visual feedback. Rust/JavaScript communication uses the Quiet Mark bridge namespace. View/document generations must be checked before applying asynchronous results to a reader.

### 5.2 Local IPC and window ownership

Local IPC coordinates single-instance file handoff, readiness, and reader-window actions. The socket suffix is `com.theauthor.quietmark.sock`. Each reader is associated with its own Dioxus runtime and component scope; work targeting a reader must execute in that reader's scope. Registry references must not keep a closed reader runtime alive. A readiness response is valid only for the correct committed document marker in the active document root; stale, missing, nested, or error-view markers must not be treated as ready.

`crates/quietmark/src/window/` owns native reader and child-window lifecycle. `crates/quietmark/src/ipc/` and `crates/quietmark-lsp/` own local handoff and coordination. `cli.rs` and `main.rs` define application launch options and routing.

### 5.3 Frontend and asset loading

The frontend is TypeScript built by Vite/Rolldown. `frontend/src/main.ts` initializes common reader behavior. Feature-specific controllers are split across `frontend/src/`; shared styles live in `frontend/style/`.

The large feature libraries are dynamically loaded through `frontend/src/libraries.ts` when needed:

- highlight.js for code highlighting;
- KaTeX for formulas and auto-render in the math child window;
- Pele for Mermaid diagrams;
- html2canvas for capture/copy and math-image operations.

The shared loaders coalesce concurrent imports and cache successful module loads within the JavaScript context. Vite/Rolldown emits dynamic imports as chunks under `chunks/`. The frontend build copies the full output to `crates/quietmark/assets/frontend/`; copying only `main.js`/`main.css` is invalid because dynamic imports need their emitted chunks.

`crates/quietmark/build.rs` recursively discovers emitted JavaScript and CSS files and generates the runtime asset manifest. Debug builds serve assets from the generated directory. Release builds embed compressed manifest entries in the executable and decompress each asset on first request. Decompressed release bytes are cached per asset in process-wide `OnceLock<Vec<u8>>` values. Therefore lazy loading defers the cost of unused features, but a library/chunk requested once is not currently evicted after use.

### 5.4 Markdown and frontmatter memory behavior

`crates/quietmark-markdown/src/frontmatter.rs` uses borrowed `Cow<str>` slices for the document body when possible. This avoids an extra owned body copy when no frontmatter is present and avoids a second owned body copy when the frontmatter is removed. YAML parsing structures and generated frontmatter HTML still allocate. Preserve delimiter recognition, YAML mapping validation, consumed-line count, source mapping, and rendered output when changing this path.

Parsing/rendering of a document can allocate output HTML, heading metadata, source mappings, DOM nodes, images, and feature-library state. The source-level optimizations do not establish a numeric RAM saving. Measure the full application process tree and the actual workload before claiming a memory target has been met.

## 6. Persistence and data ownership

Configuration and runtime records use platform-specific directories under the `quietmark` name. On Windows, configuration normally lives under `%APPDATA%/quietmark/` and local application data under `%LOCALAPPDATA%/quietmark/`. Directory resolution can fall back to `~/.quietmark/`.

| Data | File or owner |
|---|---|
| Preferences | `config.json` |
| Keyboard presets and overrides | `keys.toml` |
| Preferences window dimensions | `preferences-window.json` (logical width/height only) |
| Reader state | `state.json` |
| Bookmarks and saved places | `bookmarks.json` |
| Visits and reading positions | `visits.json` |
| Pinned searches | `pinned-searches.json` |
| Highlights and notes | Per-document records, managed by `highlights.rs` and `highlights/` |

Data-store helpers provide atomic writes, canonical file identity, private access policy, and notifications across windows. A source update or packaging change must not delete or overwrite user-owned records. Preferences diagnostics are local and bounded; they must not include document contents, raw paths, URLs, field values, or raw error text/stacks.

## 7. Content safety boundaries

Raw HTML modes are Filter (default), Escape, and Allow. Filter is not a general-purpose security sandbox. Allow is for trusted documents only. HTML embed/figure content is kept in isolated script-free frames. Preserve sanitization, URL handling, and source-range boundaries when modifying parsing or rendering. Treat untrusted Markdown as untrusted input and test malformed markup, links, images, and source mappings.

## 8. Source navigation

| Concern | Primary locations |
|---|---|
| Application entry and CLI | `crates/quietmark/src/main.rs`, `cli.rs` |
| Windows and child windows | `crates/quietmark/src/window/` |
| Reader UI and Preferences | `crates/quietmark/src/components/`, `components/content/`, `components/preferences_window.rs` |
| Reactive reader state | `crates/quietmark/src/state/` |
| File rendering and coordination | `crates/quietmark/src/components/content/file_viewer.rs`, `frontend/src/render-coordinator.ts` |
| Markdown engine | `crates/quietmark-markdown/src/` |
| Configuration and schema | `crates/quietmark-config/src/`, `schemas/config.schema.json` |
| Keyboard engine | `crates/quietmark-keybindings/src/`, `crates/quietmark/src/keybindings/` |
| IPC | `crates/quietmark-lsp/src/`, `crates/quietmark/src/ipc/` |
| Frontend runtime and styles | `frontend/src/`, `frontend/style/`, `frontend/build/`, `frontend/vite.config.ts` |
| Embedded frontend assets | `crates/quietmark/assets/frontend/`, `crates/quietmark/build.rs`, `crates/quietmark/src/assets/` |
| Windows packaging | `platform/windows/`, `.github/workflows/bundle.yml` |
| Test inputs and harness | `samples/`, `tools/tab-model-tests/` |

## 9. Maintenance invariants

When changing reader behavior or architecture:

1. Preserve existing Markdown output, source-line mapping, heading IDs, links, and copy semantics unless the feature explicitly changes them.
2. Keep state scoped to the correct reader and view; reject stale asynchronous callbacks using document/view generations.
3. Do not let tabs, child windows, IPC registries, or callbacks retain a closed reader runtime.
4. Keep dynamic-import chunks in the packaged frontend asset manifest; test the installed executable, not only the Vite output.
5. Preserve old-config defaults and the generated schema when configuration types change. Regenerate `schemas/config.schema.json` through the repository's documented process.
6. Preserve user-owned config, bookmarks, reading positions, highlights, and notes during upgrades.
7. Keep security boundaries for raw HTML and embedded content intact.
8. Make performance claims only from repeatable measurements using the same documents, window count, warm/cold conditions, and memory metric.
