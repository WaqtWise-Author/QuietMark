# QuietMark 0.50.0 — Full Screen, fixed themes and direct portable download

Updated from the delivered 0.49.0 source on 20 November 2026.

## Approved changes

- Hide the Full Width Content toolbar button. Keep its state, persistence and
  shared full-width CSS/policy because Full Screen depends on them.
- Label the mode **Full Screen** in the header, menus, command palette,
  shortcuts and Reading settings. Remove F11 from the toolbar tooltip only;
  F11/Escape behavior and stored action/CSS/config IDs remain compatible.
- Offer **Light** and **Dark** only in the toolbar, settings and commands.
  New configuration defaults to Light. Legacy Auto settings migrate once to
  the startup OS appearance, persist as explicit Light/Dark and stop following
  OS changes. Explicit modes and palette slots are preserved. Probe failure
  falls back to Light; save failures retain a fixed session choice and use the
  existing error reporting. Old `theme.set_auto` custom shortcuts map to Light
  rather than breaking a shortcut file. Shared decoding and standalone HTML
  export keep their existing Auto compatibility.
- Stage only the verified GUI `QuietMark.exe`; remove any obsolete README from
  local staging. Upload that one file with `archive: false` in upload-artifact
  v7. The artifact/download is named **QuietMark.exe**, without a ZIP or companion
  README. Direct downloads may be larger. Installer and console artifacts,
  binary verification, SHA-256 equality and WebView2 requirements are unchanged.

## Verification

| Check | Result |
|---|---|
| Frontend regression tests | 489 passed in 44 files |
| Rust config/keybindings/Markdown/LSP/types/page tests and doctests | 681 passed |
| Portable production/model/UI harness | 57 passed |
| Frontend lint, TypeScript and format | Passed |
| Desktop, standalone-page, embed and library production assets | Built |
| Rust format and Clippy (config/keybindings + portable harness) | Passed |
| Workflow YAML/direct-file upload contract and source diff | Checked |

The portable harness uses production UI markup and fixed-mode policy with a
mock OS probe. It does not prove native Windows mouse or pixel behavior.
No Windows executable/installer or live GitHub Actions run was built here:
the Linux host lacks Microsoft's native Windows build tools. PowerShell staging
was reviewed statically, not executed on Windows. The normal workflow still
runs the desktop suite and verifies the GUI executable before upload.

## Windows acceptance

1. Build on GitHub or run `just ci`, `just build`, `just verify-bundle` and
   `just portable` on Windows. Download the individual **QuietMark.exe** artifact;
   confirm it arrives directly and opens without extracting a ZIP.
2. Check the Full Width Content toolbar button is absent. Enter/exit Full
   Screen with its button, menu, F11 and Escape. Hover the button and verify
   the tooltip says only Full Screen. Check margins and original window layout.
3. Select Light/Dark from the toolbar and Appearance settings. Verify there
   are only two choices and changing Windows appearance does not change QuietMark.
   Test legacy Auto config/saved state once in each OS mode, then restart.
4. Check maximized startup, tabs/detach, text selection/copy, whole-document
   copy, links, search, scrolling, full-screen hand panning, idle cursor hiding,
   Ctrl+wheel current zoom/notice, saved default zoom and printing.
