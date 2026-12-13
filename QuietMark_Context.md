# Quiet Mark — Project Context

This document is the current technical and product reference for **Quiet Mark v0.1.0**. It describes the application as it is implemented in the source distribution: product behavior, architecture, design, configuration, persistence, testing and release requirements. Code and committed configuration types are authoritative for implementation details. Verification status is recorded separately from product specifications. This revision includes the Find in Document update dated **2026-11-22**, the performance/asset-loading checkpoint dated **2026-12-12**, and the H1/H2 heading-divider preference dated **2026-12-13**. Performance changes are recorded in section 9.2 and `PERFORMANCE-REMEDIATION-2026-12-12.md`; the heading-divider setting is recorded in `HEADING-DIVIDER-PREFERENCE-2026-12-13.md`. Neither checkpoint has yet passed the full frontend/Rust/Windows release gates.

## 1. Product identity and purpose

Quiet Mark is a private Windows desktop application for reading local Markdown documents, including large technical books and SQL learning material. Its primary purpose is a quiet, comfortable, distraction-free reading experience with reliable navigation, annotations and independent document views.

| Property | Value |
|---|---|
| Public application name | Quiet Mark |
| Version | 0.1.0 |
| Author | The Author |
| Publisher | The Author |
| Copyright | Copyright 2026 The Author |
| Platform | Windows 10/11 x64, MSVC |
| Native package / executable | `quietmark` / `quietmark.exe` |
| Bundle identifier | `com.theauthor.quietmark` |
| Application interface | English |
| Distribution | Windows x64 NSIS setup EXE |
| Configuration schema | `urn:quietmark:config:0.1.0` |
| App icon | Navy/champagne/ivory closed Q and open book |

The icon assets are `crates/quietmark/assets/QuietMark.png` and `platform/windows/QuietMark.ico` (seven standard sizes). The welcome screen uses the application icon and name. About presents the application identity, version, author, publisher and configuration-directory access. `PROVENANCE.md` records upstream attribution.

## 2. Reading and document features

- Open local Markdown files and folders through the reader, file picker, drag/drop and supported Windows file associations. Ordinary reading works locally and offline; external links and remote media may require network access.
- Display rendered Markdown, frontmatter, heading hierarchy, lists, tables, footnotes, alerts, code fences, images, links, math and diagrams. The Markdown engine supports wiki links, definition lists, heading attributes, superscript/subscript, smart punctuation and URL autolinking.
- Code syntax highlighting uses highlight.js and includes SQL and its other supported languages. KaTeX renders formulas; Mermaid renders diagrams. HTML figure fences use isolated, script-free frames.
- File explorer, saved places, recent history, fuzzy-search command palette, Find in Document, heading Contents, link previews and backlinks support document navigation.
- Bookmarks, highlights, notes, pinned searches and reading positions are part of the reading workflow. These records are stored locally. Highlights, notes and reading positions belong to their documents. Pinned search patterns are application-wide in `pinned-searches.json` and are applied to the active document in each reader. The reader does not rewrite the source Markdown when making annotations.
- Copy text, code, tables and images using the relevant controls and context menus. Copy Document Content copies the complete original Markdown including syntax and frontmatter, from the active file's immutable rendered source. Image, math and diagram child windows and capture operations remain supported. Printing uses document-focused print styles.
- Document file watching, reload, source-line anchors and render coordination maintain the reading experience when a file or view changes.

### 2.1 Find in Document (updated 2026-11-22)

Find is a single row in the reader header, with a text field, live result status, Previous, Next, Pin Search and Close controls. Clear remains a separate control inside the field. In Full Screen it uses the existing explicitly requested floating Find surface. Interface labels remain English.

| Interaction | Behavior |
|---|---|
| Ctrl+F / Edit → Find | Open or refocus Find. A selected text fragment can seed the query; otherwise refocusing an already open field preserves its contents. |
| Type or edit a query | Preview all matches without scrolling or moving keyboard focus. No match is selected yet; status shows `0 / N`. |
| First Enter / Next / F3 after changing the query | Select and scroll to the first match, centered through the existing scroll controller. |
| Subsequent Enter / Next / F3 | Advance one match and wrap from the last match to the first. The query remains in the field. |
| Shift+Enter / Previous / Shift+F3 | Step backwards and wrap from the first match to the last. With no current match, start at the last match. |
| Result status | Show the one-based current result and total, such as `3 / 12`. A nonempty unmatched query shows `No results`. Previous/Next are disabled when there are no matches. |
| Tab / Shift+Tab | Use normal keyboard focus traversal through Find controls; these keys no longer navigate matches in the shipped Search presets. |
| Pin Search | Explicitly save the current nonempty pattern. Do not clear the query, move the document or reset the current result. Pin is disabled for an empty query. |
| Clear | Empty the field, remove temporary search marks, restore overlapping pinned marks and keep the field focused. |
| Close / Escape in normal reading | Close Find and remove temporary search marks. Existing pins and annotations remain. Reopening starts with an empty field unless a text selection seeds it. |
| Escape in Full Screen | Preserve the existing native rule: exit Full Screen first, even while Find is open. |
| Switch document tabs | Preserve the existing tab policy: close Find and clear transient search state. Search history and query restoration per tab are not added in this update. |

Navigation from the controls, the Edit menu and keyboard uses the same dispatcher. The dispatcher supplies the live field value so Enter can search correctly even if it arrives before a queued input evaluation. Repeated evaluations of the same query against the same document root do not reset an already selected result. Pin updates and document reload reapplication preserve the current index, clamp it when fewer matches remain and do not initiate scrolling. Search field teardown runs as a window-owned task and does not clear a newly mounted field during a rapid close/reopen or tab switch. A delayed Pin operation is ignored when its reader's document revision has changed or Find has closed.

Search navigation only visits the active transient query. It no longer falls back to an unrelated pinned pattern when the query is empty or has no results. Pinned results remain reachable through Contents. Matches use non-overlapping ranges, preventing repeated characters (for example `ana` in `banana`) from duplicating rendered text. Status uses an accessible live region; controls have explicit names and native button activation. The field remains uncontrolled to preserve input method composition.

**Scope retained in this update:** ordinary Find is literal, case-insensitive and searches the existing rendered-text scope, including inline code and tables. It does not search across separate formatting text nodes, inside fenced code blocks, rendered math, Mermaid diagrams or isolated embedded frames. Match Case/Whole Word controls, expanded code-block/cross-format matching and per-tab remembered queries remain optional follow-up work. Existing user-defined shortcut overrides in `keys.toml` are preserved; an explicit custom Enter → Pin binding continues to override the new shipped preset until the user changes it.

Key owners: `components/find.rs`, `keybindings/dispatcher/search.rs`, `components/app_menu.rs`, `quietmark-keybindings/src/presets/{default,vim,emacs}.toml`, `frontend/src/find-in-page.ts`, `frontend/src/keyboard-interceptor.ts`, `frontend/style/components/header.css` and `strings/ui.json`.

## 3. Windows and document tabs

### 3.1 Reader windows

Every newly created reading window starts **Maximized**, including the first window, explicit New Window and a detached document tab. Maximized is a native window state; the taskbar and title bar remain available. Manual restore, resize and minimize use normal Windows behavior. Reader geometry is fixed at creation by the maximized policy and is not a user-configurable preference.

Ordinary external file opening targets the last focused visible reader, or another visible reader if needed, creating a reader if none is available. A new file opens a new tab. A file already open in the target reader normally focuses its existing tab. Explicit New Window and Duplicate Tab are separate operations. F11 Full Screen is a temporary reading mode, independent of maximization.

`crates/quietmark/src/window/main.rs` owns reader construction, registration, visibility and focus. `ipc/` and `quietmark-lsp` coordinate file handoff and readiness. `cli.rs` and `main.rs` define the desktop launch contract; explicit `--open=new`, last-focused routing, theme selection and ready-waiting are supported desktop operations.

### 3.2 Tabs

The tab strip is above the reader workspace and below the native caption. It supports opening, switching, closing, reordering and detaching tabs. The Plus button opens the file picker and stays outside the horizontally scrolling tab list. Keyboard arrows/Home/End, close controls, context-menu key and Shift+F10 provide keyboard access. Escape cancels tab dragging. A detached tab is removed from its source only after its destination mounts successfully; transferring tabs are skipped for navigation and are not available for duplication.

Each tab has a unique `TabId`, its own document history, source-line scroll anchor and content zoom. The active tab is projected into the shared viewer signals; inactive tabs are model entries rather than extra live WebViews. The reader persists document reading positions, but independent tab sessions, including the complete open tab set, are in-memory for the current application session.

### 3.3 Duplicate Tab

Right-click a document tab and choose **Duplicate Tab**, or use the keyboard context menu. The new active tab is inserted immediately beside its source. It initially copies the source view's anchor, current zoom and document navigation history. The two views refer to the same file but can then be navigated independently.

| Per-tab state | File-level shared state |
|---|---|
| Reading position and pending scroll anchor | Filesystem document and file identity |
| Current content zoom | Bookmarks |
| Back/forward document history | Highlights and notes |

Same-file views display compact ordinal numbers separate from the truncated filename. Ordinals identify the currently open views visually; the stable internal identity is the tab ID. Welcome and transferring entries cannot be duplicated.

Same-file switching is guarded by a committed view stamp, `data-quietmark-view` (reload revision and request). File loading, scroll restoration and Ctrl+wheel requests check view identity, not merely file path. Stale asynchronous reports cannot update another view of the same document. Pending navigation anchors take precedence over delayed reading-position reports.

Implementation owners: `tabs.rs`, `state/app_state/tabs.rs`, `components/tabs.rs`, `components/tabs/drag.rs`, `components/content/file_viewer.rs`, `components/content.rs`, `scroll_anchor.rs`, `components/app/wheel_zoom.rs` and `frontend/src/wheel-zoom.ts`.

## 4. Full Screen and zoom

### 4.1 Distraction-free Full Screen

F11 toggles native borderless Full Screen; bare Escape exits it directly, including when search, Contents or another overlay is open. Repeated keydown must not repeatedly toggle the mode. On exit the preceding native window placement and maximized state are restored. The mode belongs to the current window and is not persisted.

The document is the only visible surface by default. Header, tabs, rail, sidebar, visible Contents ruler, margin trace and copy-hover chrome are suppressed. Normal scrolling, keyboard navigation, links, selection and content zoom remain active. Search and command palette can be explicitly opened without restoring the full toolbar.

Reading settings control independent left/right margins from 0% to 25% (default 3% each). They affect document padding only and are reduced on narrow displays when required for readable content. Auto-hide Cursor is on by default with a three-second delay, configurable from one to ten seconds. Mouse activity reveals the pointer; dragging, interactive overlays and an unfocused/hidden window suspend hiding. Disabling the preference or exiting Full Screen restores the cursor.

### 4.2 Contents and heading depth

The right-edge Contents hit area reveals the original ruler ticks on hover or keyboard focus. Clicking opens a Contents overlay without reflowing the reading surface. It stays open on pointer leave and heading navigation until dismissed by the toggle, an outside press, F11 or Escape.

**Preferences → Reading → Full Screen → Maximum Heading Level** controls the deepest displayed Markdown heading in this mode. Six inclusive choices are available: H1, H2, H3, H4, H5 and H6. Selecting H3, for example, displays H1–H3. H6 is the default and reset value. Normal reading uses all heading levels.

The preference is global and autosaved as `reading.fullScreen.maxHeadingLevel`. Its effective unsigned value is clamped to 1–6. The setting is available regardless of cursor-hide configuration. Configuration changes apply live, without reloading the document or moving the reading position.

**Preferences → Markdown → Headings → Divider beneath H1 and H2 headings** controls Primer's bottom border for level-one (`#`) and level-two (`##`) headings. It defaults to enabled. Disabling it removes only the border; the headings remain semantic H1/H2 elements and keep their typography, margins and padding. The preference is stored as `typography.showHeadingBorders` and applies live to open reader windows without re-rendering Markdown.

`AppState::contents_headings()` derives the visible list from the complete heading signal. Both the gutter ticks and the Contents list use this list; navigation uses stable heading IDs and steps only through visible entries. The source Markdown, full parser heading information, anchor IDs and heading links are independent of this filtering. If every heading is filtered out, the disclosure remains available with “No headings match the selected level”. Highlights and pinned search lists remain accessible. A document with no headings follows the ordinary headingless behavior.

The reading indicator uses the last visible heading at or above the reading fold (or the first visible heading when above it). When levels are filtered, hidden-section mark colors are attributed to the preceding visible heading without duplicate colors; marks before the first visible section remain in the document and mark lists.

Key owners: `quietmark-config/src/full_screen_config.rs`, `components/content/preferences_view/tabs/reading_tab.rs`, `state/app_state.rs`, `components/content/gutter.rs`, `keybindings/dispatcher/contents.rs`, `frontend/src/reading-position.ts`, `frontend/style/components/distraction-free.css`.

### 4.3 Hand scrolling and text interaction

In Full Screen, dragging with the primary mouse button over blank rendered space pans the document vertically. Text hit-testing distinguishes real text rectangles from paragraph padding and wrapped-line gaps. Selection, links, code, tables, media, buttons and standard modified/touch/pen gestures retain their normal behavior. Pointer capture maintains the gesture; release, capture loss, blur, document replacement, an overlay and mode exit terminate it. Escape cancels a pan and retains its Full Screen exit behavior.

### 4.4 Current content zoom

Ctrl+vertical wheel adjusts only the active tab's current content zoom in normal and Full Screen modes. The zoom uses a 0.1 step and a 0.5–5.0 range. High-resolution wheel deltas accumulate, and the browser's own Ctrl+wheel zoom is prevented. Feedback appears at bottom center for one second after the last accepted change. It is not document content and does not print.

The wheel bridge tags requests and feedback with view identity and resets accumulated deltas on tab switch. Open Preferences follows the originating reader's current zoom using its live read-only broadcast; the saved default zoom is independent. Sidebar and media-window zoom have their own owners.

## 5. Preferences and application configuration

### 5.1 Preferences window

Preferences is a separate, resizable native window. Only one Preferences child window is registered at a time; opening it again focuses the existing instance. Its current-setting snapshot belongs to the reader that originally opened it. Its first-use inner size is **880 × 640 logical px**, with a normal minimum of **600 × 480**. It is not maximizable. When necessary, dimensions are fitted to a smaller monitor work area.

Every creation centers the actual outer native frame (including caption and border) in the monitor work area of the originating reader, excluding the Windows taskbar. Primary monitor is the fallback when the originating monitor is unavailable. Physical placement and logical saved dimensions account for DPI scaling.

Only the last valid manually changed width and height are persisted in `preferences-window.json` under the local application data directory (`%LOCALAPPDATA%/quietmark/` on Windows). Position is calculated afresh at each opening. The resize handler coalesces pending size writes on a 400 ms timer, retries failures, and flushes pending values on close with a final bounded retry. Invalid/minimized sizes and automatic DPI transitions are not intentional user resize events. Missing or invalid saved dimensions are handled with defaults.

The native geometry owner is `crates/quietmark/src/window/preferences.rs`. Preferences UI lives in `components/preferences_window.rs` and `components/content/preferences_view/`.

### 5.2 Preferences navigation

| Pane | Responsibility |
|---|---|
| Startup | Default or last-closed theme, zoom, panel and temporary roots at app startup; default or last-focused theme, zoom and panel for new readers. |
| Appearance | Fixed Light/Dark modes, per-mode palette choices and interface icon enlargement. |
| Reading | Current/default document zoom, reading-time estimation, document typography and Full Screen margins, cursor hiding/delay and maximum heading depth. |
| Markdown | Markdown rendering options, heading permalinks, H1/H2 divider visibility and raw HTML handling. |
| Panel | Sidebar size, zoom, pinning, peek, open behavior, visible files, minimum document width and recent trace. |
| Keybindings | Keyboard preset and customizable action bindings. |
| About | App identity, version, author, publisher and configuration-directory access. |

The six main panes share one draft configuration signal; About is a separate navigation entry. The controls preview eligible changes, autosave via the preference debounce and broadcast configuration revisions to open windows. Reset controls restore shipped values. Config and keybinding files reload independently; malformed files preserve the last good in-memory value, or use defaults on first launch, and save failures are reported. Only changed files are written.

### 5.3 Default configuration

`quietmark-config::Config` and `schemas/config.schema.json` define the persisted contract. The following is the shipped configuration shape (shortcut settings are in `keys.toml`):

```json
{
  "$schema": "urn:quietmark:config:0.1.0",
  "directory": {
    "onStartup": "default"
  },
  "markdown": {
    "autoLinkUrls": true,
    "math": true,
    "htmlEmbed": true,
    "wikiLinks": true,
    "superscript": true,
    "subscript": true,
    "definitionLists": true,
    "headingAttributes": true,
    "smartPunctuation": true,
    "headingPermalinks": false,
    "rawHtml": "filter"
  },
  "theme": {
    "defaultTheme": "light",
    "lightTheme": "light",
    "darkTheme": "dark",
    "iconSize": 0.0,
    "onStartup": "default",
    "onNewWindow": "default"
  },
  "sidebar": {
    "defaultPinned": false,
    "defaultWidth": 280.0,
    "defaultShowAllFiles": false,
    "defaultZoomLevel": 1.0,
    "minContentWidth": 640.0,
    "recentTrace": "hidden_when_sidebar",
    "recentTraceCount": 6,
    "onOpen": "keep_open",
    "peekOnHover": true,
    "pinOn": "click",
    "onStartup": "default",
    "onNewWindow": "default"
  },
  "zoom": {
    "defaultZoomLevel": 1.0,
    "onStartup": "default",
    "onNewWindow": "default"
  },
  "typography": {
    "measure": 60.0,
    "lineHeight": 1.5,
    "fontFamily": "sans",
    "customFontFamily": "",
    "fontSize": 16.0,
    "showHeadingBorders": true
  },
  "reading": {
    "fullScreen": {
      "leftMargin": 3.0,
      "rightMargin": 3.0,
      "autoHideCursor": true,
      "cursorHideDelaySeconds": 3,
      "maxHeadingLevel": 6
    },
    "showTime": true,
    "wordsPerMinute": 230,
    "minMinutes": 3
  }
}
```

Typography settings use line measure 30–100 em (default 60), line height 1.2–2.2 (default 1.5, step 0.05), base font size 12–24 px (default 16), and Sans/Serif/Mono/Custom font choices. `showHeadingBorders` controls the Primer divider beneath Markdown H1 and H2 headings and defaults to `true` to preserve the existing appearance. It is a presentation preference: it changes only the CSS border, not parsed HTML, heading IDs, Contents navigation, heading margins or padding. Document font size and zoom are separate controls: font size does not scale images or diagrams. Custom font lists are validated before use. Icon enlargement ranges from 0% to 100% in whole steps (default 0%, scale 1–2).

Serde supplies defaults for absent configuration sections and absent fields within partial sections (including directory, theme, sidebar, zoom, Markdown, typography, reading and Full Screen). Explicit valid values are preserved; invalid explicit values remain errors. Unknown keys are tolerated at runtime, while the editor schema describes the supported properties strictly. User-selected `$schema` values are preserved during save. Keybindings have independent preset/override handling; unrecognized action IDs are skipped. The generated schema must match the production configuration types.

## 6. User interface and design system

`DESIGN.md` defines the visual and interaction contract. The reader prioritizes content, low visual noise, predictable geometry and accessibility over decorative interface elements.

- The tab strip and document Header use the shared canvas token `--bg-color`, with a thin separator and a 2 px accent rule for the active tab. Inactive hover is a subtle 4% ink wash. Hovering Close changes only its glyph ink to `--error-color`; the transparent target and tab geometry remain stable. Keyboard focus has a visible outline.
- The Windows native caption follows the resolved Light/Dark theme. System-owned accent colors, frame and native controls remain under Windows control. Exact matching to a custom OS accent is not guaranteed.
- Semantic colors come from Primer primitives through `frontend/style/variables.css`. Supporting UI text uses `--text-secondary` at full opacity (a 65% muted/35% primary mixture); avoid compounding muted-label opacity. The text contrast target is WCAG AA; adapted palettes target 4.5:1 text and 3:1 control/focus contrast.
- Selectable modes are Light and Dark. The theme picker includes the nine original GitHub palettes, Light Balanced Contrast, and six reading adaptations: Solarized Light, Gruvbox Light, Rosé Pine Dawn, Catppuccin Latte, Nord and Gruvbox Dark. Light Balanced Contrast mixes differing endpoint colors 50:50 in sRGB while retaining the default white canvas. Custom reading palettes are mapped by `frontend/build/reading-palettes.json` → `reading-themes.ts` → generated theme CSS → semantic variables. Theme changes do not need external downloads.
- UI typography uses Segoe UI/system sans and Consolas/monospace as appropriate. The English UI string sources are `crates/quietmark/strings/ui.json` and `frontend/src/strings.json`; UTF-8 document content, paths, formulas and code are supported.
- Header controls adapt to available width, with collapsed redundant commands accessible in menus. Sidebar layout protects document width. Icon hit areas and layout spacing scale with the configured icon enlargement; glyphs do not shrink to fit. Copy controls and file actions reveal on keyboard focus as well as hover.
- Preferences uses a fixed flex root and an independent settings scroll pane. At widths below 680 px, the navigation becomes a horizontally scrolling strip. Segmented controls wrap; long notes and menus use bounded scrolling. Welcome content is capped at 720 px and reserves a 96 × 96 px icon slot.
- Find and command palette have independent Clear-in-place and Close actions, with stable control geometry. Find additionally exposes named Previous/Next and Pin controls with live status. Enter/Shift+Enter navigate Find; Tab/Shift+Tab traverse controls. Semantic buttons own Enter/Space activation; reader shortcuts do not duplicate the action. Contents Enter and F11/Escape retain their specialized behavior.
- Chrome tooltips use `hooks/chrome_tooltip.js` and `.chrome-tooltip`. Dynamic labels use `data-qm-tooltip`; static title attributes are supported. Tooltips respond to label changes, disabled/unmounted triggers, Escape and viewport collision. Document link previews and document titles are independent.
- Use the shared focus styles, forced-colors scrollbar fallback and reduced-motion policy. Tabs and temporary reading chrome are excluded from printing.

## 7. Architecture and implementation contracts

### 7.1 Stack

- Rust 1.99.0, workspace crates listed below; Dioxus Desktop/CLI 0.7.10, Tao/Wry/WebView2; x86_64-pc-windows-msvc.
- Frontend: Node 24, pnpm 10.34.4, TypeScript, Vite, Primer CSS/primitives, highlight.js, KaTeX, Mermaid-related renderer, html2canvas. Build dependencies and versions are governed by `frontend/package.json` and `pnpm-lock.yaml`; Rust dependencies by Cargo manifests and lockfiles.
- Desktop JS/CSS/icon assets are built through `frontend/vite.config.ts` and consumed by the native app's frontend asset integration. Desktop setup installs the controllers for scrolling, rendering, keyboard, mouse, clipboard/capture and view coordination.
- `frontend/src/main.ts` initializes the common runtime without eagerly importing the large rendering/capture libraries. `frontend/src/libraries.ts` dynamically loads and caches highlight.js, KaTeX, Pele (Mermaid) and html2canvas when their features need them. Vite/Rolldown emits lazy chunks under `assets/frontend/chunks/`.
- The frontend build copies the complete output into `crates/quietmark/assets/frontend/`. `crates/quietmark/build.rs` recursively creates an asset manifest from emitted JS/CSS files. Debug builds read these files from disk; release builds embed compressed files and decompress each one on first request. Release decompressed bytes are retained in per-asset `OnceLock` caches for the life of the process. Lazy loading defers the initial cost; it does not currently unload a library or free a chunk after use.
- `crates/quietmark-markdown/src/frontmatter.rs` returns a borrowed `Cow<str>` body when frontmatter is absent or removed, avoiding a full owned body copy in this extraction path. Generated frontmatter HTML and YAML parse structures still allocate.

| Workspace crate | Responsibility |
|---|---|
| `crates/quietmark` | Native application, Dioxus components, app state, native windows, local stores, IPC integration, shortcuts and OS services. |
| `crates/quietmark-config` | Typed configuration, defaults, validation/schema, themes, settings/keybinding persistence. |
| `crates/quietmark-keybindings` | Actions, presets, binding resolution, context-aware keyboard engine. |
| `crates/quietmark-lsp` | Local IPC transport, framing, requests, methods and readiness coordination. |
| `crates/quietmark-markdown` | Markdown parsing/rendering, headings, source ranges, links, media and raw HTML handling. |
| `crates/quietmark-types` | Shared types such as theme and file-open behavior. |

### 7.2 Core ownership and invariants

`state/app_state.rs` provides the central reactive reader state with focused submodules for tabs, document/history, zoom, Full Screen, layout and sidebar. `FileViewer` loads Markdown, manages file watching and render profile/generation, highlights, link previews and search reapplication. `state/rendered_source.rs` defines `RenderedSource` (immutable source, path, monotonic generation), re-exported from `state.rs`. Copy Document Content and highlight work validate this identity against the current document. Keep complete source and heading metadata available even when the UI displays a filtered outline.

The Markdown engine owns source mapping and heading IDs. Frontend controllers own DOM interaction, scroll anchoring, render coordination, text hit-testing and visual feedback. The Rust/JS bridge uses the QuietMark namespace. Document and view generations distinguish same-path tab switches from ordinary reloads; stale work must be discarded before applying scroll, zoom, readiness or annotation state.

IPC is local, with socket suffix `com.theauthor.quietmark.sock`. Each reader registers a weak reference to its owning Dioxus runtime and component scope alongside its state. IPC tab activation, externally requested theme changes and cross-window tab-transfer acknowledgement execute in the target reader’s scope, including when the native event loop has no current Dioxus runtime or a different reader is active. Pending readiness requests are checked when the reporter starts listening as well as on notifications. Registry references do not prolong a closed reader’s runtime lifetime. It supports single-instance file handoff, readiness, explicit reader placement policy and normal window coordination. A successful ready response requires the correct committed document marker in the actual document root; missing, stale, nested or error-view markers do not signal success. The installed-app smoke test relies on this contract.

### 7.3 Data protection and persistence

Config files live in the platform configuration directory under `quietmark/` (normally `%APPDATA%/quietmark/` on Windows). Runtime user records use the platform local data directory under `quietmark/` (normally `%LOCALAPPDATA%/quietmark/`). Directory resolution can fall back to `~/.quietmark/`.

| Record | Storage / owner |
|---|---|
| Preferences | `config.json`, typed config and atomic persistence |
| Keybindings | `keys.toml`, preset plus overrides |
| Preferences window dimensions | `preferences-window.json`, logical width/height |
| Reader state | `state.json`, theme, zoom, panel, temporary roots and internal full-width state |
| Bookmarks and saved places | `bookmarks.json` |
| Visits and reading positions | `visits.json` |
| Pinned searches | `pinned-searches.json` |
| Highlights and notes | Per-document records, `highlights.rs` and `highlights/` |

Data-store helpers provide atomic writes, canonical file identity, private access policy and shared notifications across windows. The application must preserve user-owned records when updating source code or packaging a release. Preferences diagnostics are local and bounded (256 KiB); collect only numeric geometry, DOM counts, fixed error categories and numeric stack coordinates, not document text, paths, URLs or raw errors.

Raw HTML handling offers Filter (default GFM-style tag filtering), Escape (render HTML as text) and Allow (trusted documents only). Filter is not a general-purpose security sandbox. Keep sanitization and isolated HTML-fence boundaries intact. Treat untrusted document content as a security boundary; test malformed markup, links and source ranges. Dependency security and large-document performance require appropriate dedicated verification; do not infer them from ordinary unit tests.

## 8. Build, test and release

### 8.1 Windows build environment

Use Windows 10/11 x64 with Visual Studio C++ Build Tools and Windows SDK, PowerShell 7, the pinned Rust toolchain and target, Node 24, pinned pnpm, Just, NASM, NSIS and Dioxus CLI 0.7.10. WebView2 is a runtime prerequisite. Use a developer PowerShell for local native builds. `BUILD-WINDOWS.md` provides the detailed procedure.

| Command | Purpose |
|---|---|
| `just fmt` | Apply pinned Rust and frontend formatters, including portable harness. |
| `just fmt-check` | Strict formatting checks. |
| `just check` | Frontend assets, Rust Clippy with warnings denied, frontend lint/type check and harness Clippy. |
| `just test` | Workspace all-target/all-feature tests, doctests, Vitest and portable tests. |
| `just ci` | Complete verification and Rust documentation with warnings denied. |
| `just build` | Build desktop assets, stage verified WebView2 bootstrapper and build Windows NSIS installer. |
| `just verify-bundle` | Verify x64 GUI subsystem, static CRT and icon. |
| `just portable` | Optional local staging of the verified desktop executable. |
| `just standalone` | Optional local console-subsystem desktop build. |

The desktop binary output is `target/dx/quietmark/release/windows/app/quietmark.exe`. The setup output is under `target/dx/quietmark/bundle/`.

`just frontend::assets` runs the production Vite build and copies the complete output, including dynamic-import chunks, into `crates/quietmark/assets/frontend/`. The Rust build script discovers JavaScript/CSS assets recursively and generates the runtime allowlist. Debug builds read those files from disk; release builds embed compressed copies in the executable and cache each decompressed file in a `OnceLock`. The module loader also retains loaded feature libraries in the current JavaScript context. See `PERFORMANCE-REMEDIATION-2026-12-12.md` for the memory lifecycle caveat and benchmark plan.

### 8.2 Test strategy

The workspace contains Rust unit and integration tests, Markdown snapshots, keybindings tests, config serialization/schema checks and frontend Vitest tests. `tools/tab-model-tests` is a separate host-compatible production/model/SSR contract harness, not a distribution format. It imports or extracts real production logic with limited native stand-ins: Document, HistoryManager, ScrollAnchor, Tabs, CLI and reader creation policies, immutable rendered source/copy, current zoom, theme and Preferences controls. It helps catch native-only logic drift without WebView2; it does not establish Windows GUI behavior.

Useful harness commands:

```sh
cargo test --locked --manifest-path tools/tab-model-tests/Cargo.toml
cargo clippy --locked --manifest-path tools/tab-model-tests/Cargo.toml --all-targets -- -D warnings
```

For host testing on Linux, specify `--target x86_64-unknown-linux-gnu` when required by the workspace target setup.

### 8.3 GitHub Actions release pipeline

The single release workflow is `.github/workflows/bundle.yml`, displayed as **Quiet Mark Windows x64** in Actions. It uses manual `workflow_dispatch`, one `windows-latest` job, 120-minute timeout, read-only repository permissions and same-ref concurrency cancellation. It is designed to conserve build minutes by checking quality and correctness before packaging. Use a complete source-tree checkout matching this context.

The workflow performs these operations in order:

1. Check out the source and configure pinned Rust, Node, pnpm, SHA-256-verified Just 1.58.0 and NASM. Restore Rust caches for both the workspace and `tools/tab-model-tests`; allow Rust cache saving after failed runs, subject to GitHub cache keys and quota. Restore the pnpm store, install frontend dependencies once with the frozen lockfile, and save the store after a successful install on a cache miss.
2. Normalize Rust and frontend formatting with pinned tools; regenerate `schemas/config.schema.json` from production config types using `QUIETMARK_UPDATE_SCHEMA=1` and clear the flag. Record the disposable-checkout diff without committing it to the repository.
3. Run distinct named stages for strict Rust/frontend format checks, one production frontend asset build, frontend lint/types and Vitest, workspace and portable Clippy, workspace Rust unit/integration tests and doctests, portable tests and Rust documentation. `--no-fail-fast` lets Cargo run other test executables after a test failure when compilation succeeds. Independent stages continue following failed checks when their prerequisites are available; each keeps its real exit status. `just ci` remains available locally. The documentation recipe exports `RUSTDOCFLAGS=-D warnings` via Just's recipe environment attribute, independent of shell syntax. Documentation generation remains a required quality gate; its output is not a release artifact.
4. Require success for every required verification stage before building. Restore and verify the pinned Dioxus CLI 0.7.10; save it on a cache miss after successful verification, before building the installer.
5. Build the NSIS installer and verify the native executable.
6. Run `platform/windows/test-installer.ps1` with a ten-minute smoke-test timeout: silent installation, executable and runtime checks, launch, IPC readiness for two documents and a return to the first, shutdown, uninstall and verify removal and retained WebView2. The reader and IPC probe processes log stdout and stderr; the smoke test enables Rust backtraces and distinguishes a reader exit from a failed readiness response.
7. Publish only after all required stages and smoke tests pass: a single direct `*-setup.exe` via `actions/upload-artifact@v7`, `archive: false`, `if-no-files-found: error` and seven-day retention.
8. Write a unified Release Verification Summary based on actual step outcomes (Passed, Failed, Cancelled or Not run), including installer upload. Native command output is recorded by `platform/windows/run-check.ps1` with exit-code propagation. On failure, upload available stage logs, summary, formatting/schema diff and smoke-test diagnostics. Individual test counts remain in step logs.

The source distribution is a complete project ZIP; the release artifact is the installer EXE. The workflow does not build separate portable/console application artifacts. Its quality gates are not substitutes for native user acceptance.

### 8.4 Installer and WebView2

`crates/quietmark/Dioxus.toml` selects the custom NSIS template `platform/windows/installer.nsi` with `webview_install_mode = "Skip"`; the template owns prerequisite handling. `QuietMarkEnsureWebView2` runs before application file copying. `platform/windows/webview2.nsh` checks Edge Update's runtime version (`pv`) in HKLM/HKCU and 32/64-bit registry views and requires a version greater than 0.0.0.0, without altering the installer registry view.

If the runtime exists, installation continues without downloading or running the bootstrapper. Otherwise the installer extracts and runs the embedded Microsoft Evergreen Bootstrapper (`/silent /install`) and rechecks runtime presence with bounded polling; a nonzero bootstrapper result is tolerated only if presence is confirmed. If the prerequisite remains missing, installation stops before copying the app with recovery guidance. Uninstallation preserves the shared runtime.

`prepare-webview2.ps1` downloads the official HTTPS bootstrapper at build time and verifies valid Microsoft Corporation Authenticode signing. The generated prerequisite staging directory is excluded by `.gitignore`. `file-associations.nsh` provides Markdown/text registration. `DIOXUS-TEMPLATE-LICENSE.txt` documents the upstream template license.

## 9. Current verification status and acceptance criteria

**Current release status: native release acceptance is pending.** The supplied GitHub Actions diagnostics demonstrate that the CI Optimization source checkpoint passed every pre-build check, built the Windows x64 setup, verified the native binary and installed it with the existing WebView2 runtime. Opening the second document through IPC failed after the GUI reader panicked outside its Dioxus runtime. The current source implements scoped UI dispatch and adds regression coverage; native compilation, tests and installer acceptance must be repeated for this source revision. The failed setup was not published.

| Verification | Status |
|---|---|
| Pinned toolchain and dependencies | Passed on tested checkpoint |
| Formatting, schema generation and parity | Passed on tested checkpoint |
| Production frontend assets, lint and full TypeScript type checking | Passed on tested checkpoint |
| Frontend Vitest | 396 passed in 39 files |
| Workspace and portable Clippy (`-D warnings`) | Passed on tested checkpoint |
| Workspace Rust unit and integration tests | 1,216 passed |
| Workspace Rust doctests | 6 passed |
| Portable harness tests | 71 passed |
| Rust documentation | Passed on tested checkpoint |
| Windows installer construction and native binary verification | Passed on tested checkpoint |
| Silent installation and WebView2 presence | Passed on tested checkpoint |
| Installed reader IPC smoke test | Failed at second probe on tested checkpoint; retest required |
| Scoped dispatch regression test | Added; not yet executed |
| Full checks and native build for current source | Pending |
| Direct Setup EXE publication | Pending |
| Manual Windows acceptance (including multiple readers, detached tabs and Preferences geometry) | Pending |

The counts above come from the actual `rust-tests.log`, `rust-doctests.log`, `portable-tests.log` and `frontend-tests.log` in the supplied diagnostics, not from a new local build. The current smoke-test contract remains strict: the actual first document, second document and return to the first must all report readiness, the reader must remain alive and close normally, and uninstall must leave the shared WebView2 runtime installed. The new unit regression exercises runtime and scope selection outside Dioxus and across two VirtualDoms, including the context-menu global signal and source-only state update. No new third-party dependency is required. All existing verification gates remain required.

Additional verification evidence includes successful source archive, manifest, lockfile and schema checks; TypeScript, CSS, JavaScript, JSON, TOML and YAML syntax checks; and Chromium fixtures covering Light/Dark tab styling, stable close-button hover, keyboard menu and button activation, responsive Preferences, search clearing, header layout, tooltip lifecycle and collision, long notes, forced colors, same-path scroll restoration, rapid switching, wheel-zoom identity, stale-event rejection, Contents navigation, F11 and document readiness. Chromium fixtures use production JavaScript/CSS with representative DOM fixtures and native-service test doubles where necessary; they are not native Windows end-to-end tests.

A verified release requires successful Windows installer construction, native binary verification, installer and application smoke testing, direct setup artifact upload and a successful final Release Verification Summary. Passing automated tests alone does not establish those outcomes. Full dependency vulnerability auditing and large-document performance profiling remain separate verification activities without established results.

Native acceptance must verify maximized startup/New Window/Detach, ordinary file opening and explicit duplication, independent scroll and zoom under rapid same-file switching and detach, F11/Escape and cursor behavior, heading-depth filtering and live updates, copy/printing/annotations, keyboard and context-menu interactions, theme/caption behavior, Preferences centering in the correct work area and size persistence across application restart, multiple monitors/mixed DPI, and installer behavior on clean Windows with WebView2 present, missing or unavailable offline. Use the full acceptance checklist in `BUILD-WINDOWS.md`.

### 9.1 Local verification of the Find update (2026-11-22)

These checks were executed against the source in this distribution on a Linux host. They are separate from the earlier Windows CI checkpoint above and do not update its historical test counts or establish a verified installer release.

| Check | Observed result |
|---|---|
| Frontend formatting (`pnpm exec oxfmt --check`) | Passed for all frontend TypeScript/JavaScript/CSS sources. |
| Frontend lint and TypeScript (`pnpm check`) | Passed. |
| Frontend suite (`pnpm test`) | 415 tests passed in 41 files. Includes navigation, live-query bridge scripts extracted from the production Rust components, focus, input-method/native button behavior, pinned highlights, reloads and rendered-text preservation. |
| Production frontend assets (`pnpm build`) | Passed. |
| Rust workspace and portable harness formatting | Passed with the pinned Rust 1.99.0 formatter. A pre-existing multiline expression in `window/main.rs` was normalized by rustfmt; its behavior is unchanged. |
| Keybinding tests (`cargo test --locked -p quietmark-keybindings --target x86_64-unknown-linux-gnu`) | 158 tests passed: 154 unit tests plus Find, Full Screen and tab integration tests. All three presets are covered. |
| Configuration tests (`cargo test --locked -p quietmark-config --target x86_64-unknown-linux-gnu`) | 77 tests passed, including keybinding/config persistence contracts. |
| Portable production/model/SSR harness | 73 tests passed. The actual HeaderFind component is compiled and SSR-rendered, and the actual search dispatcher compiles against Dioxus document APIs. Native action dispatch/store effects are stand-ins in this harness. |
| Clippy for keybindings and the portable harness (`--all-targets -- -D warnings`) | Passed. |
| New Chromium fixture attempt | Not executed successfully: the local browser could not start because the host disallowed its process-singleton socket. No visual/browser acceptance is claimed for this revision. |
| Native Windows build, GUI interaction and installer/IPC smoke test | Not run for this revision; still required in the Windows workflow. The earlier scoped-dispatch/installer acceptance gate remains open. |

The verified frontend changes add no third-party dependency. Workspace/frontend/portable lockfiles and the persisted configuration schema remain unchanged. Full native workspace tests, Windows document rendering/focus/scroll behavior (including rapid tab switching and Full Screen), accessibility appearance at narrow widths and installer acceptance remain required before release. See the added Find checklist in `BUILD-WINDOWS.md`.

### 9.2 Performance and frontend asset loading checkpoint (2026-12-12)

The source tree now contains the first performance remediation changes: lazy imports for highlight.js, KaTeX, Pele and html2canvas; Vite/Rolldown code splitting into `chunks/`; a generated Rust asset manifest for debug and release; release-time compressed embedding of all discovered JS/CSS chunks; and borrowed `Cow` Markdown body handling around frontmatter extraction. These changes are documented in `PERFORMANCE-REMEDIATION-2026-12-12.md`.

| Check | Status |
|---|---|
| Source inspection and documentation alignment | Completed for this checkpoint. |
| `git diff --check` | Passed. |
| TypeScript syntax-only transpilation | Passed for 16 changed TypeScript files; full type resolution was not performed. |
| Cargo TOML / package JSON parse, version alignment and asset allowlist | Passed static checks. |
| Relative Markdown links | Passed for the current documentation files. |
| Frontend dependency install and full `pnpm check` | Not run; pnpm and project dependencies are unavailable. Node 22.16.0 is present, below the documented Node 24 build requirement. A `tsc` attempt cannot resolve `@types/node` and `vite/client` because dependencies are not installed. |
| Frontend Vitest and production bundle generation | Not run. |
| Rust formatting, Clippy, tests and release compilation | Not run; Cargo/Rust are unavailable. |
| Windows WebView2 GUI and installer acceptance | Not run; requires the Windows workflow. |
| Before/after RAM, startup and rendering benchmarks | Not run. No numeric memory improvement is claimed. |

The release asset lifecycle is intentionally explicit: release JS/CSS assets are embedded compressed, but each asset's decompressed bytes remain in a `OnceLock<Vec<u8>>` after first request. The JavaScript module loader and `libraries.ts` references also retain imported libraries within their JavaScript context. This checkpoint delays unused feature costs; it does not provide post-use eviction. A verified release still requires every gate in `BUILD-WINDOWS.md`.

## 10. Source navigation

The full implementation is organized under the paths below. Relative paths use the repository root. Consult the corresponding code before changing a contract.

| Area | Primary locations |
|---|---|
| Build and platform | `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, `justfile`, `.github/`, `platform/windows/`, `crates/quietmark/Dioxus.toml` |
| Application entry and native windows | `crates/quietmark/src/main.rs`, `cli.rs`, `window.rs`, `window/` |
| Reader UI and settings | `crates/quietmark/src/components/`, particularly `content/`, `app/`, `sidebar/`, `tabs.rs`, `preferences_window.rs` |
| Reading model | `crates/quietmark/src/state/`, `tabs.rs`, `history.rs`, `scroll_anchor.rs`, `visits.rs`, `reading_time.rs` |
| Annotations and storage | `crates/quietmark/src/bookmarks.rs`, `highlights.rs`, `highlights/`, `pinned_search.rs`, `roots.rs`, `utils/data_store.rs` |
| Local IPC | `crates/quietmark-lsp/`, `crates/quietmark/src/ipc/` |
| Configuration | `crates/quietmark-config/src/`, `crates/quietmark/src/config.rs`, `schemas/config.schema.json` |
| Headings and Markdown | `crates/quietmark-markdown/src/`, `crates/quietmark-markdown/tests/` |
| Keybindings | `crates/quietmark-keybindings/src/`, `crates/quietmark/src/keybindings/` |
| Frontend runtime and UI styles | `frontend/src/`, `frontend/style/`, `frontend/build/`, `frontend/vite.config.ts` |
| Portable test harness | `tools/tab-model-tests/` |
| Samples | `samples/` |
| Product/design/build references | `README.md`, `QuietMark_Context.md`, `DESIGN.md`, `BUILD-WINDOWS.md`, `PERFORMANCE-REMEDIATION-2026-12-12.md`, `HEADING-DIVIDER-PREFERENCE-2026-12-13.md`, `PROVENANCE.md` |

### Active source file inventory

The following inventory covers the source distribution, including the Find and performance checkpoints. Generated dependencies and build products are excluded.

```text
.cargo/config.toml
.gitattributes
.github/actions/setup-toolchain/action.yml
.github/workflows/bundle.yml
.gitignore
BUILD-WINDOWS.md
CLEANUP-REVIEW.md
Cargo.lock
Cargo.toml
DESIGN.md
PERFORMANCE-REMEDIATION-2026-12-12.md
HEADING-DIVIDER-PREFERENCE-2026-12-13.md
PRE-RELEASE-REMEDIATION-2026-11-21.md
PROVENANCE.md
QuietMark_Context.md
README.md
READER-CORE-NOTES.md
RELEASE-NOTES-0.1.0.md
RELEASE-NOTES-0.47.0.md
RELEASE-NOTES-0.48.0.md
RELEASE-NOTES-0.49.0.md
RELEASE-NOTES-0.50.0.md
UI-REVIEW-2026-11-21.md
VERSION
WINDOW-UI-REVIEW-2026-11-21.md
clippy.toml
crates/quietmark-config/Cargo.toml
crates/quietmark-config/src/atomic_write.rs
crates/quietmark-config/src/behavior.rs
crates/quietmark-config/src/color_theme.rs
crates/quietmark-config/src/directory_config.rs
crates/quietmark-config/src/font_stack.rs
crates/quietmark-config/src/full_screen_config.rs
crates/quietmark-config/src/lib.rs
crates/quietmark-config/src/persistence.rs
crates/quietmark-config/src/reading_config.rs
crates/quietmark-config/src/schema.rs
crates/quietmark-config/src/sidebar_config.rs
crates/quietmark-config/src/theme_config.rs
crates/quietmark-config/src/typography_config.rs
crates/quietmark-config/src/zoom_config.rs
crates/quietmark-keybindings/Cargo.toml
crates/quietmark-keybindings/src/action.rs
crates/quietmark-keybindings/src/action_keys.rs
crates/quietmark-keybindings/src/bindings.rs
crates/quietmark-keybindings/src/codes.rs
crates/quietmark-keybindings/src/context.rs
crates/quietmark-keybindings/src/engine.rs
crates/quietmark-keybindings/src/hint.rs
crates/quietmark-keybindings/src/keymap.rs
crates/quietmark-keybindings/src/lib.rs
crates/quietmark-keybindings/src/presets.rs
crates/quietmark-keybindings/src/presets/default.toml
crates/quietmark-keybindings/src/presets/emacs.toml
crates/quietmark-keybindings/src/presets/vim.toml
crates/quietmark-keybindings/src/resolve.rs
crates/quietmark-keybindings/src/shortcut.rs
crates/quietmark-keybindings/tests/find.rs
crates/quietmark-keybindings/tests/full_screen.rs
crates/quietmark-keybindings/tests/tabs.rs
crates/quietmark-lsp/Cargo.toml
crates/quietmark-lsp/src/client.rs
crates/quietmark-lsp/src/framing.rs
crates/quietmark-lsp/src/jsonrpc.rs
crates/quietmark-lsp/src/lib.rs
crates/quietmark-lsp/src/methods.rs
crates/quietmark-lsp/src/protocol.rs
crates/quietmark-lsp/src/server.rs
crates/quietmark-lsp/src/socket.rs
crates/quietmark-lsp/src/writer.rs
crates/quietmark-markdown/Cargo.toml
crates/quietmark-markdown/src/block.rs
crates/quietmark-markdown/src/engine.rs
crates/quietmark-markdown/src/engine/annotate.rs
crates/quietmark-markdown/src/engine/code.rs
crates/quietmark-markdown/src/engine/hooks.rs
crates/quietmark-markdown/src/engine/lines.rs
crates/quietmark-markdown/src/engine/links.rs
crates/quietmark-markdown/src/engine/outline.rs
crates/quietmark-markdown/src/engine/reading.rs
crates/quietmark-markdown/src/engine/source_map.rs
crates/quietmark-markdown/src/engine/video.rs
crates/quietmark-markdown/src/engine/wiki.rs
crates/quietmark-markdown/src/error.rs
crates/quietmark-markdown/src/frontmatter.rs
crates/quietmark-markdown/src/headings.rs
crates/quietmark-markdown/src/images.rs
crates/quietmark-markdown/src/lib.rs
crates/quietmark-markdown/src/line_endings.rs
crates/quietmark-markdown/src/links.rs
crates/quietmark-markdown/src/options.rs
crates/quietmark-markdown/src/post_process.rs
crates/quietmark-markdown/src/reading.rs
crates/quietmark-markdown/src/remote_media.rs
crates/quietmark-markdown/src/rewrite.rs
crates/quietmark-markdown/src/sanitize.rs
crates/quietmark-markdown/src/urls.rs
crates/quietmark-markdown/tests/blocks.rs
crates/quietmark-markdown/tests/links.rs
crates/quietmark-markdown/tests/pipeline/alerts.rs
crates/quietmark-markdown/tests/pipeline/containers.rs
crates/quietmark-markdown/tests/pipeline/errors.rs
crates/quietmark-markdown/tests/pipeline/images.rs
crates/quietmark-markdown/tests/pipeline/line_endings.rs
crates/quietmark-markdown/tests/pipeline/main.rs
crates/quietmark-markdown/tests/pipeline/options.rs
crates/quietmark-markdown/tests/pipeline/reading_profile.rs
crates/quietmark-markdown/tests/pipeline/rebased_links.rs
crates/quietmark-markdown/tests/pipeline/remote_media.rs
crates/quietmark-markdown/tests/pipeline/source_ranges.rs
crates/quietmark-markdown/tests/pipeline/tables.rs
crates/quietmark-markdown/tests/pipeline/toc.rs
crates/quietmark-markdown/tests/pipeline/video.rs
crates/quietmark-markdown/tests/pipeline/wiki_links.rs
crates/quietmark-markdown/tests/samples.rs
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@01-inline.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@02-blocks.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@03-math-and-diagrams.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@04-frontmatter.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_headings_as_before@05-beyond-gfm.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@01-inline.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@02-blocks.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@03-math-and-diagrams.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@04-frontmatter.md.snap
crates/quietmark-markdown/tests/snapshots/samples__samples_render_as_before@05-beyond-gfm.md.snap
crates/quietmark-types/Cargo.toml
crates/quietmark-types/src/file_open_behavior.rs
crates/quietmark-types/src/lib.rs
crates/quietmark-types/src/theme.rs
crates/quietmark/Cargo.toml
crates/quietmark/Dioxus.toml
crates/quietmark/assets/.gitignore
crates/quietmark/assets/QuietMark.png
crates/quietmark/build.rs
crates/quietmark/justfile
crates/quietmark/src/assets.rs
crates/quietmark/src/assets/frontend.rs
crates/quietmark/src/assets/images.rs
crates/quietmark/src/backlinks.rs
crates/quietmark/src/bookmarks.rs
crates/quietmark/src/cache.rs
crates/quietmark/src/cli.rs
crates/quietmark/src/components.rs
crates/quietmark/src/components/app.rs
crates/quietmark/src/components/app/capture_listener.rs
crates/quietmark/src/components/app/drag_drop_overlay.rs
crates/quietmark/src/components/app/drop_handlers.rs
crates/quietmark/src/components/app/full_screen.rs
crates/quietmark/src/components/app/goto_listener.rs
crates/quietmark/src/components/app/keybinding_engine.rs
crates/quietmark/src/components/app/listeners.rs
crates/quietmark/src/components/app/mouse_navigation.rs
crates/quietmark/src/components/app/ready_reporter.rs
crates/quietmark/src/components/app/selection_listener.rs
crates/quietmark/src/components/app/shortcut_overlay.rs
crates/quietmark/src/components/app/wheel_zoom.rs
crates/quietmark/src/components/app_menu.rs
crates/quietmark/src/components/bookmark_button.rs
crates/quietmark/src/components/content.rs
crates/quietmark/src/components/content/context_menu.rs
crates/quietmark/src/components/content/context_menu/copy_as.rs
crates/quietmark/src/components/content/context_menu/copy_code_as.rs
crates/quietmark/src/components/content/context_menu/copy_path_as.rs
crates/quietmark/src/components/content/context_menu/copy_table_as.rs
crates/quietmark/src/components/content/context_menu/data.rs
crates/quietmark/src/components/content/context_menu/highlight_ops.rs
crates/quietmark/src/components/content/context_menu/image_ops.rs
crates/quietmark/src/components/content/context_menu/source_ops.rs
crates/quietmark/src/components/content/context_menu_state.rs
crates/quietmark/src/components/content/file_error_view.rs
crates/quietmark/src/components/content/file_viewer.rs
crates/quietmark/src/components/content/file_viewer/viewer_window_bridge.rs
crates/quietmark/src/components/content/gutter.rs
crates/quietmark/src/components/content/preferences_view.rs
crates/quietmark/src/components/content/preferences_view/current_zoom.rs
crates/quietmark/src/components/content/preferences_view/form_controls.rs
crates/quietmark/src/components/content/preferences_view/form_controls/choice_row.rs
crates/quietmark/src/components/content/preferences_view/form_controls/option_cards.rs
crates/quietmark/src/components/content/preferences_view/form_controls/preference_item.rs
crates/quietmark/src/components/content/preferences_view/form_controls/reset_line.rs
crates/quietmark/src/components/content/preferences_view/form_controls/slider_input.rs
crates/quietmark/src/components/content/preferences_view/form_controls/theme_picker.rs
crates/quietmark/src/components/content/preferences_view/form_controls/toggle_row.rs
crates/quietmark/src/components/content/preferences_view/main_view.rs
crates/quietmark/src/components/content/preferences_view/tabs.rs
crates/quietmark/src/components/content/preferences_view/tabs/about_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/appearance_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/keybindings_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/markdown_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/panel_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/reading_tab.rs
crates/quietmark/src/components/content/preferences_view/tabs/startup_tab.rs
crates/quietmark/src/components/content/search_handler.rs
crates/quietmark/src/components/content/trace.rs
crates/quietmark/src/components/content/welcome_view.rs
crates/quietmark/src/components/context_menu.rs
crates/quietmark/src/components/context_menu/menu_item.rs
crates/quietmark/src/components/context_menu/position.rs
crates/quietmark/src/components/document_name.rs
crates/quietmark/src/components/find.rs
crates/quietmark/src/components/header.rs
crates/quietmark/src/components/header/breadcrumb_menu.rs
crates/quietmark/src/components/highlight_card.rs
crates/quietmark/src/components/icon.rs
crates/quietmark/src/components/image_window.rs
crates/quietmark/src/components/main_app.rs
crates/quietmark/src/components/matched.rs
crates/quietmark/src/components/math_window.rs
crates/quietmark/src/components/mermaid_window.rs
crates/quietmark/src/components/palette.rs
crates/quietmark/src/components/pinned_marks.rs
crates/quietmark/src/components/popover.rs
crates/quietmark/src/components/preferences_window.rs
crates/quietmark/src/components/preferences_window/diagnostics.js
crates/quietmark/src/components/preferences_window/diagnostics.rs
crates/quietmark/src/components/reading_time.rs
crates/quietmark/src/components/reorder.rs
crates/quietmark/src/components/sidebar.rs
crates/quietmark/src/components/sidebar/context_menu.rs
crates/quietmark/src/components/sidebar/file_explorer.rs
crates/quietmark/src/components/sidebar/links.rs
crates/quietmark/src/components/sidebar/quick_access.rs
crates/quietmark/src/components/sidebar/rail.rs
crates/quietmark/src/components/sidebar/recent.rs
crates/quietmark/src/components/sidebar/row_actions.rs
crates/quietmark/src/components/swatch_row.rs
crates/quietmark/src/components/tabs.rs
crates/quietmark/src/components/tabs/drag.rs
crates/quietmark/src/components/theme_selector.rs
crates/quietmark/src/components/user_highlights.rs
crates/quietmark/src/components/viewer_window_shell.rs
crates/quietmark/src/config.rs
crates/quietmark/src/document_link.rs
crates/quietmark/src/events.rs
crates/quietmark/src/files.rs
crates/quietmark/src/fuzzy.rs
crates/quietmark/src/highlight_color.rs
crates/quietmark/src/highlights.rs
crates/quietmark/src/highlights/card.rs
crates/quietmark/src/highlights/page.rs
crates/quietmark/src/history.rs
crates/quietmark/src/hooks.rs
crates/quietmark/src/hooks/chrome_tooltip.js
crates/quietmark/src/hooks/dismiss.rs
crates/quietmark/src/hooks/icon_size.rs
crates/quietmark/src/hooks/layout_budget.rs
crates/quietmark/src/hooks/viewer_window.rs
crates/quietmark/src/ipc.rs
crates/quietmark/src/ipc/parked.rs
crates/quietmark/src/ipc/queue.rs
crates/quietmark/src/ipc/ready.rs
crates/quietmark/src/ipc/request.rs
crates/quietmark/src/ipc/state.rs
crates/quietmark/src/ipc/subscribers.rs
crates/quietmark/src/ipc/window_selection.rs
crates/quietmark/src/keybindings.rs
crates/quietmark/src/keybindings/accelerator.rs
crates/quietmark/src/keybindings/dispatcher.rs
crates/quietmark/src/keybindings/dispatcher/clipboard.rs
crates/quietmark/src/keybindings/dispatcher/contents.rs
crates/quietmark/src/keybindings/dispatcher/file.rs
crates/quietmark/src/keybindings/dispatcher/highlight.rs
crates/quietmark/src/keybindings/dispatcher/palette.rs
crates/quietmark/src/keybindings/dispatcher/panel.rs
crates/quietmark/src/keybindings/dispatcher/reveal.rs
crates/quietmark/src/keybindings/dispatcher/search.rs
crates/quietmark/src/keybindings/dispatcher/window.rs
crates/quietmark/src/lib.rs
crates/quietmark/src/link_preview.rs
crates/quietmark/src/link_target.rs
crates/quietmark/src/main.rs
crates/quietmark/src/markdown.rs
crates/quietmark/src/pinned_search.rs
crates/quietmark/src/reading_time.rs
crates/quietmark/src/roots.rs
crates/quietmark/src/scroll_anchor.rs
crates/quietmark/src/state.rs
crates/quietmark/src/state/app_state.rs
crates/quietmark/src/state/app_state/document.rs
crates/quietmark/src/state/app_state/document/access.rs
crates/quietmark/src/state/app_state/document/file_ops.rs
crates/quietmark/src/state/app_state/document/history.rs
crates/quietmark/src/state/app_state/document/model.rs
crates/quietmark/src/state/app_state/focused_panel.rs
crates/quietmark/src/state/app_state/full_screen.rs
crates/quietmark/src/state/app_state/layout.rs
crates/quietmark/src/state/app_state/sidebar.rs
crates/quietmark/src/state/app_state/sidebar_cursor.rs
crates/quietmark/src/state/app_state/tabs.rs
crates/quietmark/src/state/app_state/zoom.rs
crates/quietmark/src/state/persistence.rs
crates/quietmark/src/state/rendered_source.rs
crates/quietmark/src/tabs.rs
crates/quietmark/src/text.rs
crates/quietmark/src/theme.rs
crates/quietmark/src/utils.rs
crates/quietmark/src/utils/clipboard.rs
crates/quietmark/src/utils/data_store.rs
crates/quietmark/src/utils/file.rs
crates/quietmark/src/utils/file_operations.rs
crates/quietmark/src/utils/image.rs
crates/quietmark/src/utils/kept_index.rs
crates/quietmark/src/utils/page_runtime.rs
crates/quietmark/src/utils/paths.rs
crates/quietmark/src/utils/print.rs
crates/quietmark/src/utils/screen.rs
crates/quietmark/src/utils/source_lines.rs
crates/quietmark/src/utils/task.rs
crates/quietmark/src/utils/window_title.rs
crates/quietmark/src/visits.rs
crates/quietmark/src/watcher.rs
crates/quietmark/src/window.rs
crates/quietmark/src/window/child.rs
crates/quietmark/src/window/icon.rs
crates/quietmark/src/window/index.rs
crates/quietmark/src/window/main.rs
crates/quietmark/src/window/metrics.rs
crates/quietmark/src/window/preferences.rs
crates/quietmark/src/window/preferences_geometry.rs
crates/quietmark/src/window/settings.rs
crates/quietmark/src/window/types.rs
crates/quietmark/strings/ui.json
frontend/.gitignore
frontend/build/balanced-light.test.ts
frontend/build/balanced-light.ts
frontend/build/preferences-diagnostics.test.ts
frontend/build/primer-themes-setup.ts
frontend/build/reading-palettes.json
frontend/build/reading-themes.test.ts
frontend/build/reading-themes.ts
frontend/build/write-if-changed.test.ts
frontend/build/write-if-changed.ts
frontend/icons.json
frontend/justfile
frontend/package.json
frontend/pnpm-lock.yaml
frontend/src/action-feedback.ts
frontend/src/api.ts
frontend/src/base-viewer-controller.ts
frontend/src/capture.test.ts
frontend/src/capture.ts
frontend/src/code-copy.test.ts
frontend/src/code-copy.ts
frontend/src/content-cursor.test.ts
frontend/src/content-cursor.ts
frontend/src/context-menu-handler.test.ts
frontend/src/context-menu-handler.ts
frontend/src/find-bridge.test.ts
frontend/src/find-in-page.test.ts
frontend/src/find-in-page.ts
frontend/src/find-keyboard.test.ts
frontend/src/fragment-link.test.ts
frontend/src/fragment-link.ts
frontend/src/full-screen-keys.test.ts
frontend/src/html-embed-frame.ts
frontend/src/html-embed-renderer.test.ts
frontend/src/html-embed-renderer.ts
frontend/src/idle-cursor.test.ts
frontend/src/idle-cursor.ts
frontend/src/image-window-controller.ts
frontend/src/katex-auto-render.d.ts
frontend/src/keyboard-interceptor.test.ts
frontend/src/keyboard-interceptor.ts
frontend/src/libraries.ts
frontend/src/link-preview.test.ts
frontend/src/link-preview.ts
frontend/src/main.ts
frontend/src/math-renderer.ts
frontend/src/math-window-controller.ts
frontend/src/mermaid-renderer.test.ts
frontend/src/mermaid-renderer.ts
frontend/src/mermaid-window-controller.ts
frontend/src/mouse-navigation.test.ts
frontend/src/mouse-navigation.ts
frontend/src/picture-theme.ts
frontend/src/popover.test.ts
frontend/src/popover.ts
frontend/src/preview-diagram.test.ts
frontend/src/preview-diagram.ts
frontend/src/reader-escape-integration.test.ts
frontend/src/reader-hand.test.ts
frontend/src/reader-hand.ts
frontend/src/reading-position.test.ts
frontend/src/reading-position.ts
frontend/src/render-coordinator.test.ts
frontend/src/render-coordinator.ts
frontend/src/row-hover.ts
frontend/src/runtime.test.ts
frontend/src/runtime.ts
frontend/src/scroll-anchor.ts
frontend/src/scroll-controller.test.ts
frontend/src/scroll-controller.ts
frontend/src/scroll-destination.ts
frontend/src/scroll-indicator.test.ts
frontend/src/scroll-indicator.ts
frontend/src/scrollbar-reach.test.ts
frontend/src/scrollbar-reach.ts
frontend/src/source-range.test.ts
frontend/src/source-range.ts
frontend/src/special-block-rasterizer.ts
frontend/src/sticky-table-head.test.ts
frontend/src/sticky-table-head.ts
frontend/src/strings.json
frontend/src/submenu-fit.test.ts
frontend/src/submenu-fit.ts
frontend/src/syntax-highlighter.ts
frontend/src/tab-drag.test.ts
frontend/src/tab-drag.ts
frontend/src/table-utils.ts
frontend/src/text-anchor.test.ts
frontend/src/text-anchor.ts
frontend/src/text-hit-test.test.ts
frontend/src/text-hit-test.ts
frontend/src/text.test.ts
frontend/src/text.ts
frontend/src/theme-switch.ts
frontend/src/theme.test.ts
frontend/src/theme.ts
frontend/src/user-highlights.test.ts
frontend/src/user-highlights.ts
frontend/src/video-fallback.test.ts
frontend/src/video-fallback.ts
frontend/src/viewport-queue.test.ts
frontend/src/viewport-queue.ts
frontend/src/wheel-zoom.test.ts
frontend/src/wheel-zoom.ts
frontend/style/components/action-feedback.css
frontend/style/components/app.css
frontend/style/components/buttons/bookmark.css
frontend/style/components/chrome-tooltip.css
frontend/style/components/content.css
frontend/style/components/content/code-copy.css
frontend/style/components/content/content-cursor.css
frontend/style/components/content/footnotes.css
frontend/style/components/content/frontmatter.css
frontend/style/components/content/highlights.css
frontend/style/components/content/html-embed.css
frontend/style/components/content/link-preview.css
frontend/style/components/content/margin-trace.css
frontend/style/components/content/markdown-alert.css
frontend/style/components/content/markdown-viewer.css
frontend/style/components/content/mermaid.css
frontend/style/components/content/sticky-table-head.css
frontend/style/components/content/welcome.css
frontend/style/components/contents-gutter.css
frontend/style/components/context-menu/base.css
frontend/style/components/context-menu/content.css
frontend/style/components/distraction-free.css
frontend/style/components/document-name.css
frontend/style/components/header.css
frontend/style/components/header/reading-time.css
frontend/style/components/header/theme-selector.css
frontend/style/components/highlight-card.css
frontend/style/components/icon-spacing.css
frontend/style/components/icon.css
frontend/style/components/image-window.css
frontend/style/components/left-rail.css
frontend/style/components/left-sidebar.css
frontend/style/components/left-sidebar/faces.css
frontend/style/components/left-sidebar/starred.css
frontend/style/components/matched.css
frontend/style/components/math-window.css
frontend/style/components/mermaid-window.css
frontend/style/components/palette.css
frontend/style/components/pinned-marks.css
frontend/style/components/preferences/about.css
frontend/style/components/preferences/focus.css
frontend/style/components/preferences/keybindings.css
frontend/style/components/preferences/layout.css
frontend/style/components/preferences/shared.css
frontend/style/components/preferences/slider-input.css
frontend/style/components/preferences/theme-cards.css
frontend/style/components/preferences/typography.css
frontend/style/components/row-hover.css
frontend/style/components/tabs.css
frontend/style/components/viewer-window.css
frontend/style/main.css
frontend/style/print.css
frontend/style/scrollbar.css
frontend/style/syntax.css
frontend/style/variables.css
frontend/tsconfig.json
frontend/vite-env.d.ts
frontend/vite.config.ts
frontend/vitest.config.ts
justfile
platform/windows/DIOXUS-TEMPLATE-LICENSE.txt
platform/windows/PORTABLE.txt
platform/windows/QuietMark.ico
platform/windows/dev.ps1
platform/windows/file-associations.nsh
platform/windows/install-dx.ps1
platform/windows/installer.nsi
platform/windows/make-icon.py
platform/windows/prepare-portable.ps1
platform/windows/prepare-webview2.ps1
platform/windows/run-check.ps1
platform/windows/test-installer.ps1
platform/windows/verify-bundle.ps1
platform/windows/webview2.nsh
rust-toolchain.toml
samples/01-inline.md
samples/02-blocks.md
samples/03-math-and-diagrams.md
samples/04-frontmatter.md
samples/05-beyond-gfm.md
samples/README.md
samples/assets/sample.svg
samples/stress.md
schemas/config.schema.json
tools/tab-model-tests/Cargo.lock
tools/tab-model-tests/Cargo.toml
tools/tab-model-tests/README.md
tools/tab-model-tests/build.rs
tools/tab-model-tests/src/current_zoom_sync_tests.rs
tools/tab-model-tests/src/desktop_contracts.rs
tools/tab-model-tests/src/find_ui.rs
tools/tab-model-tests/src/lib.rs
tools/tab-model-tests/src/reading_ui.rs
tools/tab-model-tests/src/theme.rs
```
