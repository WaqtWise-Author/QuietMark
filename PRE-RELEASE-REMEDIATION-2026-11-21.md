# Quiet Mark v0.1.0 — Pre-release remediation and verification

**21 November 2026. Baseline:** QuietMark_v0.1.0_Window_Preferences_UI.zip.
**Decision:** approved fixes implemented in source; release approval still depends on real Windows CI. No GitHub Actions invocation or remote repository mutation was performed.

## Review findings addressed

| Finding | Remediation | Evidence / residual risk |
|---|---|---|
| R1 | Update strict extraction from 5 obsolete names to 3 real functions, add legacy-geometry test and AST maximized invariant | 3/3 names confirmed; Rust compile pending |
| R2 | Real view revision in host AppState and shared zoom policy; reject stale same-path requests | Rust regression added, browser wheel fixture passed |
| R3 | Separate workspace integrated into `just check` and `just test`; one manual workflow | Workflow parsed; not run |
| R4 | `just fmt` then strict `just ci`, including Clippy -D warnings, frontend type/lint, all tests and docs | Local parsers pass; pinned formatters and lints pending |
| R5 | Smoke actual installed GUI and readiness of first/second/first document, close, uninstall, removal and WebView2 checks; diagnostics on failure | Ready JS tested in Chromium; Windows/PowerShell not run |
| R6 | Regenerate exact schema in runner with documented flag, then compare in ordinary tests without flag | Independent schema validation passes; byte parity pending CI |
| R7 | Remove ineffective CLI screen routing, normalize old IPC CurrentScreen to LastFocused; retain new-window | Native Rust tests added; compile pending |
| R8 | One native activation owner, local tab arrows/menu focus and skip transfers | Real browser single activation test passes; native Dioxus event ordering pending |
| R9 | Windows work area, outer bounds, mixed DPI handling, retain failed save and retry; remember intentional small-screen size | Pure Rust geometry/retry tests added; native restart/monitor tests pending |
| R10 | Shared revision check, keep pending scrolling anchor, transfer-aware tab traversal and close, stable grouped labels | Same-file browser callbacks/wheel regression passes; real detached window integration pending |

Additional work: dynamic chrome tooltips now react to label changes, removal and disabled controls; direct attribute used on dynamic tab/bookmark/pin/sidebar controls; Raw HTML Filter remains default, Allow labelled trusted-only; sanitizer control-character regression; SHA-256 verification for pinned Just archive (checksum cross-checked against Chocolatey verification manifest and independent lock listing). No new third-party versions or lockfile updates. Existing Windows bindings enable the GDI feature. Existing action version tags remain: immutable commit SHAs could not all be independently verified, so no guessed pins were introduced. Image metadata lifetime and very-large-document render optimization remain profiling work, not speculative changes. No dependency vulnerability scan or exhaustive security audit was run.

## Observed local checks

The following are fixture-level browser checks with actual changed JS/CSS and representative theme tokens, not installed Windows screenshots. Renderer and native APIs were stubbed when appropriate; readiness fixture shortened polling delays.

- light: canvas match, ink-only close hover, no layout movement, keyboard menu focus, narrow overflow PASS
- dark: canvas match, ink-only close hover, no layout movement, keyboard menu focus, narrow overflow PASS
- production scroll-restore script: same HTML, same path, stale callbacks, rapid switch PASS
- production wheel module: same-path view identity, accumulated delta reset, stale feedback rejection PASS
- Scoped TypeScript typecheck PASS
- light Preferences navigation and panel fit at 880, 600 and 360 px PASS
- light search clear states, narrow header, actual tooltip collision and Escape PASS
- dark Preferences navigation and panel fit at 880, 600 and 360 px PASS
- dark search clear states, narrow header, actual tooltip collision and Escape PASS
- long note, forced colors scrollbar PASS
- Chromium: actual native button clicks once, no shortcut leak, Contents Enter and F11 preserved PASS
- Chromium: tooltip update, removal, disabled and accessible name lifecycle PASS
- Chromium: production readiness script valid, absent, stale, error, nested forged marker PASS (shortened polling in fixture)
- Parser checks: 98 TypeScript, 55 CSS; JavaScript, JSON, TOML and YAML PASS
- JSON Schema metavalidation PASS
- Portable extraction: 3/3 selected functions exist PASS (static)
- All 3 lockfiles and frontend dependency manifest unchanged PASS

## Verification not performed

The environment lacks the pinned Rust toolchain, pnpm and project packages, and Windows/WebView2/PowerShell; Rust download DNS failed. Full Rust/native/portable compilation, exact schema generation, Clippy, rustfmt/oxfmt, pinned frontend type check, Vitest, production Vite build, native installer execution and Windows mixed-DPI/GUI acceptance are not established. The workflow intentionally normalizes source and schema on the runner before strict checks; the source archive is not represented as formatter-clean or byte-identical to generated schema. Logs/diff must be reviewed. Real duplicate-tab detach and preference persistence after restart need Windows acceptance, in addition to the model/JS regressions. No guarantee of green CI.

## Single-run release instructions

Replace the complete source tree on GitHub, deleting the obsolete `.github/workflows/ci.yml` (and any other removed files). Do not overlay old source without deleting obsolete files. Go to Actions → Quiet Mark Windows x64 → Run workflow. The manual workflow has a single Windows job; quality checks run before packaging. Only a successful job publishes the direct `*-setup.exe`. A failed job can publish a diagnostic artifact instead. After successful CI, verify F11/Escape, duplicate/rapid switch and detach, same-file independent scroll/zoom, preferences center and saved size across restart with taskbar and multiple DPI monitors, and runtime missing/offline setup in a clean Windows VM. No standalone/portable application artifact is built by the workflow.
