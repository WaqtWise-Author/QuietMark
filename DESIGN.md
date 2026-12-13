---
version: alpha
name: QuietMark
description: A private Windows Markdown reader that uses the navy/champagne/ivory Q-book icon and a quiet tabbed reading interface.
typography:
  sans:
    fontFamily: '"Segoe UI", system-ui, sans-serif'
  mono:
    fontFamily: 'Consolas, ui-monospace, monospace'
rounded:
  sm: 4px
  md: 6px
  lg: 8px
spacing:
  welcome-max: 720px
omitted:
  - section: colors
    reason: Primer supplies the original themes; frontend/build/reading-palettes.json and reading-themes.ts own the additional reading palettes. Semantic roles map in frontend/style/variables.css.
  - section: components
    reason: Existing Dioxus components and their styles remain canonical; full-screen Contents extends the existing gutter with a named behavioral variant.
---

# QuietMark interface maintenance

## Overview

Quiet Mark is a desktop reading tool for personal use on Windows x64. Keep the public application name Quiet Mark. The approved 0.1.0 icon is the navy/champagne/ivory closed-Q and open book; PNG/ICO artwork must agree. The visual reference is the existing
document reader: a quiet page, restrained controls, and the reader's chosen
Primer theme. Avoid turning the welcome or About pages into marketing pages.

The user requested removal of external project links, promotional copy and
welcome header artwork. The welcome screen uses the approved app icon with
the name Quiet Mark; About keeps the icon, name, version, and configuration directory.
Recent documents, saved places and reading controls keep their existing behavior.

## Colors

Runtime ownership stays in `frontend/style/variables.css`, which maps semantic
roles to `@primer/primitives`. Primary names use `--text-color`; supporting UI
copy uses `--text-secondary` (65% Primer muted ink mixed with 35% primary ink)
at full opacity. This moves supporting text toward the primary color without
turning it black. Sidebar rows have full opacity; active-file labels use primary
ink and inactive labels use supporting ink. Do not
fade secondary text a second time: this made hints, dates, labels and folder
paths too faint on light backgrounds. Disabled controls and decorative quiet
icons retain their separate opacity states. Document typography stays unchanged.
Verify normal UI text at WCAG AA contrast in light and dark themes.
Both themes use the same approved Q-book app icon.

Keep the nine original GitHub choices and their defaults. The six additional
reading adaptations are Solarized Light (warm ivory), Gruvbox Light (golden
parchment), Rosé Pine Dawn (rose paper/violet), Catppuccin Latte (cool grey/purple),
Nord (blue-grey/frost), and Gruvbox Dark (warm charcoal/cream). They reuse the
existing theme picker, previews, save and per-mode slots. Cards include a short
English palette description. Comfort is a personal preference, not a health claim.

Runtime token ownership follows `frontend/build/reading-palettes.json` (source
palette values and references) → `reading-themes.ts` (functional role adapter)
→ generated Primer theme stylesheet → `variables.css` and existing components.
The adapter adjusts low-contrast source inks toward black/white only as needed
to reach 4.5:1 for text on canvas, secondary surfaces, hover/active and semantic
washes, and 3:1 for control boundaries/focus. Syntax text shares that baseline.
These are QuietMark adaptations, not exact upstream ports. Custom highlight washes
use 18% ink; the original palettes retain 45%. Light/dark name prefixes remain
canonical across native code, CSS, image sources and generated standalone pages.
No external downloads happen at runtime or during a theme change.

Light Balanced Contrast sits between Light default and Light high contrast in
the picker. `frontend/build/balanced-light.ts` derives it from the installed
Primer endpoint blocks at build time, mixing differing colour tokens 50:50 in
sRGB. Endpoint aliases resolve against their own palette before mixing. Equal
aliases continue to follow their mixed source tokens. The white canvas and
default typography/geometry are retained; no existing palette or default is
changed. The same roles cover UI, table borders, links, syntax and child views.

## Typography

Markdown reader typography is controlled by `TypographyConfig`. The H1/H2
bottom divider inherited from Primer can be hidden through
`showHeadingBorders`; the default is enabled to preserve the shipped appearance.
The preference is a scoped reader CSS override: it does not alter Markdown
output, heading hierarchy or Contents navigation. The shared H1/H2 border
style is also honored when printing; dedicated print stylesheet rules are
otherwise unchanged.

The interface, menus and native dialog labels use English only. Text is bundled in `crates/quietmark/strings/ui.json`
and `frontend/src/strings.json`, with no OS language selection or translation
catalog injection. Document font presets use Windows English font stacks;
there is no CJK font selector, punctuation extension or character-based reading
speed. Keep UTF-8 for file paths, symbols, math and code. Programming language
syntax highlighting is independent of interface language. Windows controls refer to File Explorer. Internal configuration
identifiers such as `file.reveal_in_finder` remain compatible with existing files.

## Layout

Preferences own one draft signal at window scope; the form and its theme share
that draft. Theme changes set the root attribute before notifying optional
renderers. Reset controls retain their DOM identity while hidden, and theme
cards use stable theme keys. Debounced saves cancel obsolete drafts after undo.

Preferences and shortcut files reload independently. A malformed file keeps its last good
in-memory value, or defaults on first launch. Autosave writes only the changed file or files,
leaves malformed input available for repair, and reports save failures in the preferences pane.

Preferences use a fixed, inset-zero flex root and body, with min-height: 0 on
the page and scrolling pane. This removes chained viewport/percentage sizing;
it is a defensive layout change, not a confirmed fix for the Windows blank or
clipped window. Full-root font/save native-mutation replay passes in Chromium;
the affected Windows runtime still needs evidence. Preferences alone collect
local bounded diagnostics (256 KiB) beside config.json: numeric geometry, DOM
counts, fixed error categories and numeric stack coordinates. Never log raw
error messages/stacks, field values, document content, URLs or paths. Reporting
failures must preserve application behavior and the original interpreter error.

Settings > Appearance > Interface owns Icon size: an enlargement percentage
from 0 to 100, in whole steps, default 0. 0% is the original size, 50% is 1.5x,
and 100% is double. Reuse SliderInput, its numeric alternative, accessible label
and Reset to 0%. Old configuration files receive the original-size default.

Runtime ownership is ThemeConfig.icon_size → normalize_icon_size/icon_scale →
initial window HTML and hooks/icon_size.rs → root --icon-scale → Icon's original
size prop (--icon-base-size) and shared CSS geometry. Preferences preview their
draft immediately; existing reader/child windows follow the 200 ms auto-save
broadcast and new windows start at the saved scale. Hand-edited non-finite or
out-of-range values cannot leave the 1..2 scale range. Theme changes, document
zoom, app PNG/ICO and diagrams have separate owners.

Glyphs keep their original relative sizes: default 14 px, tree 16 px and nav
18 px before scaling. Related spacing interpolates between original and enlarged
values: tree rows 26..40 px, header/rail targets 30..44 px, sidebar actions
18..34 px, viewer controls 28..48 px. The rail grows from 40 to 56 px as icon enlargement goes from 0% to 100%. Copy SVGs use
16 px times the same scale and keep separate room for both Mermaid actions.
All shared glyphs remain non-shrinking flex children.

The welcome content remains capped at 720px. Its icon reserves 96px by 96px
before loading. About uses its existing centered column and version styling.
The configuration directory and its open button remain available at small heights.

Distraction-free full screen is a temporary, per-window reading mode, separate
from Full Width Content and the paragraph-dimming Focus Mode. F11 enters/exits;
Bare Escape exits directly, including from search, editable fields, open Contents
or other overlays. Outside full screen, Escape retains its normal dismiss behavior.
Repeated keydown events never toggle it repeatedly. It uses native Windows
borderless full screen, so the title bar and taskbar disappear, and restores
the window placement/maximized state through Tao on exit. Closing while it is
active saves the preceding normal window bounds, not the monitor dimensions.

Only the document remains by default: no header, rail, sidebar, visible contents ruler,
margin trace, copy-button hover controls, or scroll indicator. Wheel/keyboard
scrolling, zoom and links remain active. Search and the palette can be explicitly
requested; the find field floats above the page without returning the toolbar.
The right-edge Contents ruler is hidden at rest. Hovering its small hit area
reveals the original ticks only; clicking opens the existing Contents list as an
overlay without reflow. It stays open after pointer leave and heading navigation
until an outside press, its toggle, F11 or Escape. It uses the same typography,
current-heading/mark display and keyboard navigation as normal Contents. The
trigger also reveals on keyboard focus. Moving elsewhere does not reveal chrome.
The existing source-line scroll anchor keeps the reading location through layout
changes. The chosen full-width, sidebar, zoom and prior Focus Mode preferences
are preserved; full screen itself is never persisted.

Settings > Reading owns a Distraction-free full screen section with independent
physical Left margin and Right margin controls. Each reuses SliderInput's native
range, numeric alternative and per-field Reset to 3% action. Values are whole
percentages from 0 to 25, defaulting to 3 on both sides. They save through the
existing preferences debounce and affect only full-screen document padding,
never the Contents trigger or overlay position. Existing configuration files
receive these defaults without losing other reading settings.

`ReadingConfig.full_screen` owns the saved values and normalizes their CSS
declarations in `FullScreenConfig::css_declarations`. FileViewer combines them
with the existing typography variables. `distraction-free.css` consumes them
only under `.main-area.distraction-free`, overriding normal ruler padding. Each
side is capped at half the width remaining after 320 CSS px of document space;
below that width the margins become zero. The zoom wrapper makes percentages
retain their visible share. The existing layout/scroll-anchor effect also tracks
margin changes while full screen is active, without reloading document HTML.

## Components

| Capability | Canonical owner | Source of truth | Allowed variants | Verification |
|---|---|---|---|---|
| Interface icons | Icon and use_icon_size | ThemeConfig.icon_size, hooks/icon_size.rs and icon.css | 0..100% enlargement; decorative error/drop artwork fixed | Config/UI tests, native mutation and browser checks; Windows check pending |
| Form | PreferencesWindow draft and shared form_controls | preferences_window.rs, preferences_view/main_view.rs and preferences/shared.css | Stable reset controls and keyed theme cards; About keeps its directory row | Native mutation replay and headless regressions; Windows interaction check pending |
| Contents | Existing ContentsGutter and full-screen keyboard bridge | content/gutter.rs, contents-gutter.css and app/keybinding_engine.rs | Normal hover; full-screen hidden disclosure and persistent overlay | Frontend interaction tests, browser CSS/runtime checks; native Windows build check |
| Document tabs | TabBar, Tabs and AppState | tabs.rs, components/tabs.rs, state/app_state/tabs.rs and tabs.css | Normal opening deduplicates; explicit Duplicate Tab clones the view | Model tests, real Chromium CSS fixture and scroll/zoom bridge checks; Windows check pending |
| Scrollbar | Global application stylesheet | frontend/style/scrollbar.css | Existing scroll containers | Browser CSS preview and native check pending |

Reuse `assets::app_icon_data_url()` for both welcome and About artwork.
The welcome icon is decorative beside the Quiet Mark heading. The About path has
an accessible name. All existing menus and keyboard behavior remain owned by
their shared Dioxus components and the Windows keybinding engine.

## Do's and Don'ts

- Keep native reading, file-opening, settings and keyboard functionality.
- Preserve the canonical reading styles; use the approved Q-book PNG/ICO artwork.
- Keep GitHub, project-homepage, issue-report and author-promotion elements out of these screens.
- Do not claim native Windows verification from a Linux build or a CSS preview.

## Document tabs (0.47.0)

A compact tab strip sits above the reader workspace, below the native title bar.
The existing toolbar and Markdown rendering remain below it. Each tab keeps
its own document history, source-line scroll anchor and content zoom. The
active tab is projected into AppState's viewer signals; inactive tabs do not
keep extra WebViews alive. File opens create tabs or focus the same file's
existing tab. Links retain the active tab's back/forward history.

**Duplicate Tab** is an explicit exception to path deduplication: the right-click
menu (also Context Menu key/Shift+F10) inserts a new active view immediately
after the selected tab. It copies the source's current anchor, zoom and document
history into a distinct tab ID. Both refer to the same file and file-scoped
bookmarks, highlights and notes. Other opens still focus an existing view.
Duplicate is unavailable for Welcome or while a tab is transferring; missing-file
error tabs retain their existing file identity. Same-file views show compact
ordinal numbers, separate from the ellipsized filename. These numbers are
relative to the currently open views of that file, not persistent IDs.

The tab strip and document toolbar share the canvas role (`--bg-color`, backed
by Primer's `--bgColor-default`), not the muted sidebar surface. Preserve a thin
separator and the active tab's existing 2px accent rule. Hover on an inactive
tab is a 4% ink wash, but hovering its Close button alone leaves the tab surface
unchanged. Close is an ink-only action (`--error-color` on hover); it keeps the
same target size, transparent background and keyboard focus outline. Native
Windows caption controls remain OS-owned; custom Windows accent/title-bar
colours can still differ from the reader canvas. Do not replace the title bar
with a bespoke draggable web header for this change.

A view load stamps `data-quietmark-view` with reload revision and request.
The shared scroll restore waits on that stamp rather than a change to innerHTML;
queued scroll/zoom reports and stale completion callbacks cannot move a later
same-file tab. This extends the existing reader projection, not a second WebView.
The Plus button stays outside the horizontally scrolling list; menu height is
bounded to the viewport. Header file actions and code-copy buttons reveal on
keyboard focus as well as hover, while Full Screen keeps its existing exclusions.

The strip scrolls horizontally and supports keyboard arrows/Home/End, close
buttons, a file-picker plus button and a right-click menu. Native Windows
mouse tracking handles reorder and detach after release outside the window,
including when WebView2 no longer receives mouse events. Escape cancels a
drag. The destination must mount before the source tab is removed.

Tabs hide in distraction-free full screen and never print.
The new reader-workspace wrapper must be included in print layout rules.
Do not assume persistence of the complete tab set across process restarts,
or dragging a tab into an already existing window: these are not implemented.

Interface icon geometry uses a 24-unit SVG viewBox with equal width and
height. Hit areas, inter-control gaps, rail width and sidebar rows grow with
the existing 0..100% setting. At small widths the toolbar wraps; glyphs never
shrink to fit. Rust's layout budget includes the extra rail width.


## Reading controls (0.48.0)

Every newly created reader starts maximized, including detached tabs. Manual
resize/restore/minimize remains native; reader geometry is not configurable or
persisted. Ordinary opens reuse the last visible reader and open or focus a tab.
Explicit Duplicate Tab and New Window actions remain separate.
Copy Document Content copies the entire active file, including Markdown syntax
and frontmatter. It is available in the header, File menu, document context
menu, command palette and shortcut preferences.

Distraction-free full screen is the reading mode. Focus Mode and its dimming,
block stepping, extra spacing, action and shortcut presets have been removed.
Keyboard focus between content and panels remains ordinary navigation.

Reading preferences offer an enabled-by-default idle cursor toggle and a delay
of 1–10 whole seconds (default 3). Mouse movement reveals the pointer and starts
a fresh timer. Dragging, open overlays and a blurred/hidden window suspend
hiding. Leaving full screen or disabling the setting restores the pointer.
The cursor controller is initialized by the desktop entry only.


## Hand scrolling and wheel zoom (0.49.0)

In distraction-free full screen, blank rendered space uses a grab cursor.
Primary-button dragging pans the document vertically with an instant scroll
that follows the hand. DOM text rectangles distinguish actual text from
paragraph padding and wrapped-line margins. Text selection, links, controls,
code blocks, tables and media retain their existing interactions. Touch, pen,
secondary-button and modified gestures are left to their normal handlers.

Pointer capture keeps a pan consistent across the page. Release, capture loss,
blur, cancellation, document replacement, an overlay or leaving full screen
ends it. Escape cancels an active pan before the full-screen keyboard handler
runs. The idle cursor remains visible while a button is held; its existing
configured delay applies after release.

Ctrl+vertical wheel changes only the active reader's current content zoom,
in normal and distraction-free reading. It uses the same 0.1 grid and 0.5–5.0
range as the existing menu/keyboard actions. The browser's Ctrl+wheel zoom is
prevented. Small trackpad deltas are accumulated; requests carry the displayed
file identity so late events cannot zoom a newly selected tab. Ordinary wheel
scrolling and the existing media-window zoom controllers retain their behavior.

The applied percentage appears at the bottom centre for one second after the
last accepted change, including repeated requests at the zoom limits. Feedback
is excluded from document rendering and print. Open Preferences follows its
reader's current zoom through a separate read-only broadcast; default settings
are unchanged. Desktop setup owns these pointer/wheel listeners.

## Window and chrome contract (21 November 2026)

The quiet reading canvas remains the shared background. The native OS caption
uses the actual resolved Light/Dark theme; keep Windows controls and system
accessibility. Do not fake an exact OS accent match. The shared `.chrome-tooltip`
uses existing semantic canvas/ink/border/shadow roles and is managed by
`hooks/chrome_tooltip.js`. Document link previews stay separate. Find/Palette
clear-in-place uses a fixed slot; the separate Close action retains its meaning.

Preferences is not a reader: one window, default 880 × 640 logical px, fitted on
small monitors, minimum 600 × 480 when possible. Center its outer native frame
on the opener’s monitor every time it is created. Store the last user-changed
logical dimensions in `preferences-window.json`, never X/Y or reader geometry.
Six main panes plus About; below 680px use a horizontal scrolling nav strip
with independent settings scroll. Do not add Window or a second geometry UI.
Prefer stable targets, wrap segmented controls, and keep menu commands reachable
when redundant header controls collapse. Use existing focus tokens, forced-colors
scrollbar fallback and reduced-motion policy. See WINDOW-UI-REVIEW-2026-11-21.md.


## Release-hardening interaction rules (21 November 2026)

- The native button is the activation owner. Enter/Space must not also issue reader shortcuts; the Contents cursor exception and native F11/Escape are preserved. Transferring tabs are skipped when choosing keyboard destinations.
- Author dynamic chrome tooltip labels as `data-qm-tooltip`; legacy static `title` remains a compatibility input to the shared tooltip owner. Remove the attribute to clear it; disable/remove controls to dismiss. Reader document titles remain independent.
- Preferences centers inside monitor work area, using outer physical geometry and remembered logical width/height; do not persist a position or an automatic DPI adjustment. Reader windows always start maximized.



## Find in Document interaction (2026-11-22)

Find previews literal matches while typing without scrolling. The first Enter
selects and centers result one; later Enter advances, Shift+Enter reverses, and
both directions wrap. Previous/Next buttons and F3/Shift+F3 use the same
navigation. The query and input focus remain available during navigation.
Tab/Shift+Tab use normal focus order. Pin is explicit and leaves the field and
selected result intact. Clear empties the field in place and restores any
overlapping pinned marks; Close removes the temporary Find marks. Status is a
polite live region showing `0 / N` before navigation, then the current one-based
index, or `No results`. Navigation controls are disabled with no matches.
The existing Full Screen Escape rule takes priority. Full Screen Find retains
the existing floating surface. Custom key overrides remain user-owned.


## Runtime asset loading and performance (12 December 2026)

The startup entry must remain limited to common reader behavior. Large feature
libraries are loaded through `frontend/src/libraries.ts`: highlight.js for code
blocks, KaTeX for formulas, Pele for Mermaid, and html2canvas for capture/copy
and math-image operations. The math child window also dynamically imports
KaTeX auto-render when opened. Keep
all existing rendering behavior and supported languages when changing this
boundary. The loader shares in-flight Promises to avoid concurrent duplicate
imports and caches a successful library in the current JavaScript context.

Vite/Rolldown emits dynamic imports as JavaScript chunks below
`crates/quietmark/assets/frontend/chunks/`. The Rust build script creates the
asset allowlist from the actual emitted JS/CSS files. Debug reads them from the
asset directory; release builds embed compressed data and cache decompressed
bytes in `OnceLock` values. A chunk is therefore lazy with respect to its first
load, not evictable after use. Do not describe the change as freeing memory
when a document closes.

Markdown frontmatter extraction returns borrowed `Cow<str>` slices for the
body. Preserve the original delimiter, YAML-mapping validation, consumed-line
count, and rendered HTML behavior; this optimization is about avoiding a body
copy, not changing frontmatter semantics.

Performance claims require repeatable measurements. Record Working Set and
Private Bytes for the complete application process tree, plus cold startup,
first render, peak memory and warm document-open timings. Include plain
Markdown, code-heavy/SQL, math/diagram, capture, and multiple-window cases.
No numeric before/after saving is established by the 12 December source change.
