# Portable document, reader and UI contract tests

This harness tests production sources on a host without WebView2. It imports
Document, HistoryManager, ScrollAnchor, Tabs and English text directly. Its build
script selects the actual desktop action/command labels, the complete Markdown
copy method and its tests, the RenderedSource type, and the launch-option policy
and tests using syn. Generated Rust is formatted with prettyplease for Clippy.

The copy checks use real Dioxus signals and VirtualDom with only the relevant
AppState fields. Launch-option checks use logical-size/position stand-ins;
window services are not loaded. A syntax-based contract checks complete native
window parameter initializers, including Windows-only fixtures, against the
actual declaration.

ReadingTab, Icon and the relevant form controls are rendered using Dioxus SSR.
Only the native window ID and zoom-event transport are substituted. These checks
cover props, labels, defaults and the cursor toggle/delay markup; they do not
exercise native event delivery or pixels.

```sh
cargo test --locked --manifest-path tools/tab-model-tests/Cargo.toml --target x86_64-unknown-linux-gnu
cargo clippy --locked --manifest-path tools/tab-model-tests/Cargo.toml --all-targets -- -D warnings
```

All **57 tests** passed for 0.50.0. The full Windows workflow still runs the
actual desktop library tests. Windows window creation, maximization, WebView2
clipboard/cursor behavior, full-screen placement and printing require native
verification. This portable harness supplements those checks.


The 0.49.0 checks also compile the complete wheel-zoom bridge against Dioxus
Document, run the actual current-zoom methods/tests with real signals, and
exercise the Preferences live-zoom subscriber with a real Tokio broadcast and
VirtualDom. The hook's native window-ID import is substituted by the host ID;
the event filter/update logic is the production source. No desktop runtime
or WebView2 is loaded by this harness.

The 0.50.0 checks render the actual ThemeSelector and AppearanceTab (including
its existing input-event test), and compile the production fixed-theme resolver.
Only the OS appearance probe and unrelated palette-preview services are host
stand-ins. They verify two selectable fixed modes, the active theme, and the
one-time legacy Auto resolution even if the mock OS mode later changes.
Config tests separately exercise persistent migration with untouched zoom,
cursor preferences and custom shortcuts. Native OS probing/window rendering
still require the Windows workflow and a Windows acceptance check.


Reader-core checkpoint: the harness compiles the relocated production
state/rendered_source.rs directly. The actual desktop CLI declarations/tests,
CLI geometry/theme parser and PreferencesTab navigation enum/implementation
are now compiled on the host as well. 66 tests pass. Removed-feature controls
are absent; this remains a supplement to native Windows verification.


Find update (2026-11-22): the harness also compiles the actual HeaderFind and
search dispatcher. It renders the field, status and named controls with Dioxus
SSR, checking the count and empty/no-result button states. Only native action
delivery and pin storage are inert stand-ins; this does not test native
WebView2 event delivery, focus or scrolling. 73 harness tests pass for this
source revision. Set QUIETMARK_FIND_FIXTURES to a scratch directory when running
the Find UI tests to export their SSR markup for optional browser fixtures.
