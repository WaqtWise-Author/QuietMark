# Heading divider preference — 2026-12-13

## Confirmed existing behavior

QuietMark imports `@primer/css/dist/markdown.css` from `frontend/style/main.css`.
The locked version is `@primer/css` 22.3.3. Its `src/markdown/headings.scss`
styles both `.markdown-body h1` and `.markdown-body h2` with a bottom border;
H3–H6 do not receive that divider from this rule. The Markdown parser emits
semantic heading elements and does not insert an `<hr>` after headings.

## Change

Added `typography.showHeadingBorders`, a persistent preference exposed in
Preferences → Markdown → Headings. It defaults to `true` so existing user files
and fresh installations keep the previous appearance. When disabled, the
reader adds `hide-heading-borders` to `.markdown-viewer` and a scoped CSS rule
removes only the bottom border from H1 and H2. It leaves heading markup, IDs, Contents navigation, typography, margins and
padding unchanged. The shared H1/H2 border style is also honored when printing;
dedicated print stylesheet rules are otherwise unchanged.

## Compatibility

Older `config.json` files omit the new field; Serde supplies the default `true`.
The committed JSON Schema has been updated to include the new field and default.
The preference is global and autosaves through the existing configuration
pipeline, with changes broadcast to open windows.

## Verification status

Source-level checks and JSON parsing are performed with this change. A full
`cargo test -p quietmark-config`, `cargo check`, Windows WebView acceptance test,
and visual screenshot comparison remain required in the supported build
environment. No release version was changed.
