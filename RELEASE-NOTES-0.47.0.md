# QuietMark 0.47.0 — document tabs and Warm Gold icon

Requested changes implemented in source on 18 November 2026.

## Document tabs

- Regular file opens from the picker, sidebar, recent documents, dropped files and external IPC open or focus tabs in the selected window.
- Multiple files in one launch/request now become tabs in one window. The default external target remains the last focused visible window. An explicit `--open=new` or saved New Window preference still requests a separate window.
- A tab retains its own document/link history, source-line scroll anchor and content zoom. Reopening the same canonical file focuses its existing tab.
- The tab strip sits below the native title bar, scrolls horizontally and offers file names, close buttons and a file-picker plus button.
- Right click offers Open in New Window, Close Tab and Close Other Tabs.
- Drag along the strip to reorder. Drag outside the client area and release to open a separate window. Escape cancels. Windows mouse polling handles release outside WebView2; movement below eight physical pixels stays a click.
- A detached tab is removed from the source only after the destination mounts. If it does not acknowledge within ten seconds, the source becomes usable again. A late destination leaves a copy rather than removing a tab already resumed by the reader.
- Closing the last tab returns to Welcome. Tabs hide in focus/full-screen reading and do not appear in printed output.
- Markdown links retain the active tab's existing back/forward behavior. Dragging into an already existing window and restoring the entire tab set on restart are not included.

## Default shortcuts

| Action | Shortcut |
|---|---|
| Welcome / New Tab | Ctrl+T |
| Open File in a tab | Ctrl+O or + button |
| Close Tab | Ctrl+W |
| Next / Previous Tab | Ctrl+Tab / Ctrl+Shift+Tab |
| Close Window | Ctrl+Shift+W |
| Select a tab when tab strip has focus | Left / Right / Home / End |

These are the shipped presets. Existing user shortcut overrides remain effective.

## Icon and spacing

The approved icon direction 04 uses a cream-to-amber A on a black rounded tile.
The shared application PNG and Windows ICO were updated together. The ICO
contains 16, 24, 32, 48, 64, 128 and 256 pixel entries.

Interface glyphs retain a square SVG viewport. Icon enlargement also increases
hit targets, inter-control gaps, rail width, sidebar row height and action space.
The toolbar wraps at narrow widths rather than shrinking glyphs. The 0–100%
preference and document zoom remain separate settings.

## Validation

- Frontend: 475 tests in 40 files passed; TypeScript, Oxlint and production Vite builds passed.
- Rust keybindings: 156 tests passed (153 library, 2 full-screen, 1 tab command test).
- Portable production document/tab/history/text models: 29 tests passed, including 5 tab behavior tests.
- Actual TabBar, Icon and Popover source compiled and rendered in a Dioxus 0.7.10 SSR harness. Desktop service calls were stubbed; this is not a native GUI run.
- Targeted tab UI/state-bridge/native-drag type checking passed for the Windows MSVC target with real Dioxus, Tao and Windows bindings in an isolated harness. Window services were stubbed; this does not verify the complete desktop application.
- Full Windows cross-check was attempted and stopped while building ring because the host has no Microsoft `lib.exe`. No Windows executable or installer was built.
- A headless Chromium layout check could not start because the host denied Chromium's local socket. Pixel geometry/overlap and print output still need the Windows checks below; no successful visual layout check is claimed.

## Windows verification before release

Run `just verify` and `just build`, then `just verify-bundle` on Windows x64.

1. Open one Markdown file, then double-click another in File Explorer. Confirm one window with two tabs and no content replacement. Open several files through one CLI request and by file drop.
2. Scroll and zoom two tabs differently; switch repeatedly and check each position and back/forward history. Follow a local Markdown link in one tab and return.
3. Close background/active tabs and the final tab. Reopen an already open file; confirm it focuses the same tab.
4. Use the right-click window command on both active and background tabs; confirm reading position and that source removal happens only after the destination appears.
5. Reorder in both directions, including overflow autoscroll. Release outside each edge of the app and on a second monitor; check 100%, 125%, 150% and 200% Windows display scaling. Escape must cancel without opening a window.
6. Test the shipped tab shortcuts and a custom keys.toml override. Check native menu accelerators fire only once.
7. Test interface icon enlargement at 0%, 25%, 50%, 75% and 100%, in light/dark themes and narrow windows. Check header, rail, sidebar chevrons/actions, menus, lenses and child viewer controls for overlap or clipping. Check independent document/sidebar zoom.
8. Enter/exit focus mode and F11. Print a long document or save it as PDF: only the document should print, with all pages present.
9. Check title bar, taskbar, Alt+Tab, Welcome, About, installer and file association icons after installing the new build.

## Windows CI follow-up

The corrected source package is `QuietMark-0.47.0-tabs-ci-fixes.zip`.
The reported E0004 and E0063 errors came from missing tab actions in the desktop
label mapping and missing new fields in the native-window test fixture.
Both are corrected, together with the related command-palette mappings and
English label expectations. The test requirement has not been bypassed.

The expanded portable harness reproduced both original failures and passes all
33 tests on the corrected source; 156 keybinding tests also pass. Full native
Windows compilation and installer verification still require the Windows
workflow. See Section 13 of `QuietMark Context.md` for details.
