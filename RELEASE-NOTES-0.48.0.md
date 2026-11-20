# QuietMark 0.48.0 — Reading controls

Source update: 20 November 2026. Based on the supplied 0.47.0 tabs/CI source.
This archive contains source and build configuration; it contains no Windows executable.

## Changes

- Main reader windows start maximized. Explicit `--size` or `--position` options
  retain their requested placement; detached tabs open as movable windows.
- **Copy Document Content** copies the complete active file. Rendered Markdown
  uses its full source snapshot, preserving frontmatter, syntax, Unicode and
  line endings. The source path must match the active document. Plain text or
  a file still loading is read asynchronously using the path captured at the
  click. Read failures are logged and leave the clipboard alone.
- The copy action is available in the header, File menu, document context menu,
  command palette and shortcut preferences. Its stable action ID is
  `clipboard.copy_document_content`. Assign a shortcut in Preferences if wanted.
- Distraction-free full screen hides the idle mouse pointer after **3 seconds**.
  Reading preferences provide an on/off switch and **1–10 second** delay.
  Movement reveals it and restarts the timer. Pointer presses/dragging, open
  overlays and a blurred/hidden window suspend hiding. Exit or disable restores
  the normal cursor. The controller is initialized only in the desktop entry.
- **Focus Mode** has been removed from the state, UI, commands, three shortcut
  presets, frontend runtime, block-stepping/dimming/spacing code and styles.
  Escape, ordinary line scrolling and keyboard panel navigation remain available.
- The shared overlay query was retained with full-screen state. Reading-position
  restoration still handles full-screen, search and width/layout changes.
  Print rules now address Content directly after removal of the old wrapper.
- Updated settings serialization tests and the generated configuration schema.
  A pre-existing Clippy warning in settings recovery was fixed using a struct
  initializer while preserving its values and reload behavior.

## Configuration

Old configuration files receive safe defaults through existing Serde defaults:

```json
{
  "reading": {
    "fullScreen": {
      "leftMargin": 3,
      "rightMargin": 3,
      "autoHideCursor": true,
      "cursorHideDelaySeconds": 3
    }
  }
}
```

Runtime delays from hand-edited settings are clamped to 1–10 seconds.
Custom bindings referring to the removed Focus Mode action are unknown actions;
the existing resolver skips unknown bindings and retains other usable bindings.

## Verification

| Check | Result |
|---|---|
| Frontend Vitest | 442 passed in 40 files, including idle-cursor and normal scrolling checks |
| Frontend TypeScript, Oxlint and formatting | Passed |
| Production desktop/page/embed Vite builds | Passed |
| Rust config, keybindings, Markdown, LSP, types and page tests/doctests | 678 passed |
| Portable model/reader/UI contract harness | 47 passed |
| Rust config/keybindings Clippy, warnings denied | Passed |
| Workspace and portable Rust formatting | Passed |
| Full Windows application/test type check | Attempted; blocked in ring because Microsoft lib.exe is unavailable on this Linux host |
| Real browser pixel/print smoke test | Attempted; Chromium startup was denied by the host socket policy |
| Windows GUI, clipboard, installer and actual print output | Pending native verification |

The smaller frontend count compared with 0.47.0 reflects deletion of Focus Mode
and its dedicated tests. It does not mean that previously passing tests failed.
The portable harness compiles selected production methods and actual Reading
controls using real Dioxus/SSR, with native services substituted as documented
in tools/tab-model-tests/README.md. It is not a complete Windows build.

Commands used for the portable Rust regressions:

```sh
cargo test --locked -p quietmark-config -p quietmark-keybindings -p quietmark-markdown -p quietmark-lsp -p quietmark-types -p quietmark-page
cargo clippy --locked -p quietmark-config -p quietmark-keybindings --all-targets -- -D warnings
cargo test --locked --manifest-path tools/tab-model-tests/Cargo.toml
```

## Windows acceptance before release

1. Run `just verify`, `just build` and `just verify-bundle`.
2. Start normally from a shortcut and a Markdown association: verify maximized
   reader windows. Restore down, then test explicit CLI size/position options,
   multiple monitors/DPI scales, duplicate windows and both detach methods.
3. Copy complete documents from the header, File menu, context menu and palette.
   Verify frontmatter, code blocks, Arabic/emoji, empty files, rapid tab changes,
   reloads and plain text; check existing path and selection copy actions.
4. Enter F11 with the default three-second delay. Verify hiding over text/links,
   movement/re-hiding, delays 1 and 10, disabling/re-enabling and saved settings.
   Exercise search, contents, menus, shortcut help, text selection, Alt+Tab,
   Escape, F11 exit and close while full screen; check restored placement.
5. Verify Focus Mode is absent from toolbar/menu/palette/shortcut choices.
   Check ordinary scrolling, tabs/history, zoom and source-line navigation.
6. Print/save a long Markdown file as PDF. Confirm full content and pagination
   with the application chrome hidden. Check normal and full-screen reading.
