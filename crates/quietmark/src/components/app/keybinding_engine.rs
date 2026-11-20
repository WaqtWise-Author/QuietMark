use dioxus::document;
use dioxus::prelude::*;

use crate::state::AppState;

use super::shortcut_overlay::{
    close_shortcut_overlay, handle_shortcut_overlay_close_key, handle_shortcut_overlay_scroll_key,
    is_shortcut_overlay_visible, toggle_shortcut_overlay, ShortcutOverlayVisibility,
};

/// Key event data received from JS keyboard interceptor via dioxus.send().
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct KeyEventData {
    pub(super) key: String,
    pub(super) modifiers: u32,
    pub(super) repeat: bool,
    /// Which of the app's own fields the key was typed into, if any. A field
    /// answers a bare key out of its own bindings alone.
    #[serde(default)]
    pub(super) field: Option<String>,
    #[serde(default)]
    pub(super) overlay_open: bool,
}

/// Maximum readiness-poll attempts for the JS keyboard API before giving up.
///
/// The interceptor ships inside the multi-megabyte renderer bundle; on Windows
/// a cold WebView2 start can spend several seconds parsing it, so allow a longer
/// wait there. Each attempt sleeps 50 ms, so 200 ≈ 10 s and 50 ≈ 2.5 s. Both
/// readiness loops (keyboard interceptor and menu accelerators) share this bound.
const JS_KEYBOARD_READY_MAX_RETRIES: u32 = 200;

fn push_reserved_key_overrides_to_js() {
    let keys =
        crate::keybindings::reserved_key_overrides(&crate::keybindings::effective_bindings());
    let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string());
    let _ = document::eval(&format!(
        r#"
        (async () => {{
            let retries = 0;
            while (!window.QuietMark?.keyboard?.setReservedKeyOverrides && retries++ < {max}) {{
                await new Promise(r => setTimeout(r, 50));
            }}
            window.QuietMark?.keyboard?.setReservedKeyOverrides?.({json});
        }})();
        "#,
        max = JS_KEYBOARD_READY_MAX_RETRIES,
    ));
}

/// Set up the keybinding engine with JS keyboard interceptor bridge.
///
/// Creates the engine from current config, then establishes a JS → Rust bridge:
/// JS keyboard interceptor captures keydown events → sends via dioxus.send() →
/// Rust recv loop processes through engine → dispatches matched actions.
///
/// The engine is wrapped in `Signal<RefCell<>>` so that a separate config-change
/// listener can rebuild it without interrupting the keyboard event loop.
pub(super) fn setup_keybinding_engine(
    mut state: AppState,
    shortcut_overlay_visibility: Signal<ShortcutOverlayVisibility>,
) {
    use crate::config::CONFIG_CHANGED_BROADCAST;
    use crate::keybindings::dispatcher::dispatch_action;
    use crate::keybindings::KeyChord;
    use crate::keybindings::{Action, KeyContext, KeyMatchResult};
    use std::cell::RefCell;

    // use_signal must be called at component render level (not inside use_hook)
    let initial_config = crate::keybindings::effective_bindings();
    let engine = use_signal(|| RefCell::new(crate::keybindings::engine_for(&initial_config)));

    // The keyboard loop is spawned from use_hook so it starts exactly once
    use_hook(move || {
        // Keyboard event processing loop
        spawn(async move {
            // Wait for JS keyboard API to be ready, then register callback.
            // Retries up to JS_KEYBOARD_READY_MAX_RETRIES times (50 ms each:
            // ~2.5 s elsewhere, ~10 s on Windows) before giving up.
            let mut eval = document::eval(&format!(
                r#"
            (async () => {{
                let retries = 0;
                while (!window.QuietMark?.keyboard?.onKeydown && retries++ < {max}) {{
                    await new Promise(r => setTimeout(r, 50));
                }}
                if (!window.QuietMark?.keyboard?.onKeydown) {{
                    console.error("Keyboard interceptor API not available after timeout");
                    return;
                }}
                window.QuietMark.keyboard.onKeydown((data) => {{
                    dioxus.send(data);
                }});
            }})();
            "#,
                max = JS_KEYBOARD_READY_MAX_RETRIES,
            ));

            // Tell the interceptor which chords are native menu accelerators so
            // it does not also forward them to the engine (double-fire guard),
            // and which primary+letter chords the config binds so it does not
            // swallow them as OS-reserved shortcuts.
            push_reserved_key_overrides_to_js();

            // If JS initialization fails (timeout), recv returns Err immediately and
            // the loop never starts. Log a warning so the issue is diagnosable.
            let mut received_any = false;
            while let Ok(data) = eval.recv::<KeyEventData>().await {
                if !received_any {
                    received_any = true;
                }
                let chord = KeyChord::from_js_event(&data.key, data.modifiers);
                if chord.is_modifier_only() {
                    continue;
                }
                // Holding Escape after leaving full screen must not dismiss
                // another layer in the restored window as well.
                if data.key == "Escape" && data.modifiers == 0 && data.repeat {
                    continue;
                }
                // Full-screen Escape belongs to the native window, regardless
                // of the focused field, open Contents, or custom bindings.
                if data.key == "Escape"
                    && data.modifiers == 0
                    && *state.distraction_free_full_screen.peek()
                {
                    engine.read().borrow_mut().reset();
                    state.exit_distraction_free_full_screen();
                    super::close_context_menu();
                    state.close_sidebar_context_menu();
                    close_shortcut_overlay(shortcut_overlay_visibility);
                    crate::keybindings::dispatcher::content_cursor_eval("clearCursor");
                    continue;
                }
                let overlay_visible = is_shortcut_overlay_visible(shortcut_overlay_visibility);
                if overlay_visible
                    && handle_shortcut_overlay_close_key(&data, shortcut_overlay_visibility)
                {
                    engine.read().borrow_mut().reset();
                    continue;
                }
                if overlay_visible && handle_shortcut_overlay_scroll_key(&data) {
                    continue;
                }

                let context = match data.field.as_deref() {
                    Some("search") => KeyContext::Search,
                    Some("palette") => KeyContext::Palette,
                    // A list held open over the document is what the keys are
                    // for as long as it is there, whichever half of the window
                    // the focus was in when it was asked for.
                    _ if *state.contents_open.read() => KeyContext::Contents,
                    _ => state.focused_panel.read().key_context(),
                };
                let result = engine
                    .read()
                    .borrow_mut()
                    .process_key(&chord, data.repeat, context);

                match result {
                    KeyMatchResult::Matched(action) => {
                        if action == Action::WindowToggleDistractionFreeFullScreen {
                            engine.read().borrow_mut().reset();
                            if !data.repeat {
                                close_shortcut_overlay(shortcut_overlay_visibility);
                                dispatch_action(&action, state);
                            }
                            continue;
                        }
                        if overlay_visible {
                            engine.read().borrow_mut().reset();
                            if action == Action::Cancel {
                                close_shortcut_overlay(shortcut_overlay_visibility);
                            } else if action == Action::HelpShowKeyboardShortcuts {
                                toggle_shortcut_overlay(shortcut_overlay_visibility);
                            }
                            continue;
                        }
                        if action == Action::Cancel {
                            // Half-typed chord, everything over the document,
                            // and the cursor in the page itself: Escape drops
                            // all three. With no overlay, it leaves full screen.
                            engine.read().borrow_mut().reset();
                            let had_overlays = data.overlay_open || state.has_overlays();
                            state.dismiss_overlays();
                            super::close_context_menu();
                            state.close_sidebar_context_menu();
                            if !had_overlays && *state.distraction_free_full_screen.peek() {
                                state.exit_distraction_free_full_screen();
                            }
                            crate::keybindings::dispatcher::content_cursor_eval("clearCursor");
                            close_shortcut_overlay(shortcut_overlay_visibility);
                        } else if action == Action::HelpShowKeyboardShortcuts {
                            engine.read().borrow_mut().reset();
                            toggle_shortcut_overlay(shortcut_overlay_visibility);
                        } else {
                            dispatch_action(&action, state);
                        }
                    }
                    KeyMatchResult::Pending | KeyMatchResult::NoMatch => {
                        if overlay_visible {
                            engine.read().borrow_mut().reset();
                        }
                    }
                }
            }
            if !received_any {
                tracing::warn!("Keybinding engine: JS keyboard interceptor failed to initialize");
            }
        });
    }); // use_hook

    // Config change listener: rebuild engine when keybindings are saved.
    // `use_future` ties the task to this component, so it stops when the
    // window closes instead of outliving the `engine` signal it writes to.
    use_future(move || async move {
        let mut rx = CONFIG_CHANGED_BROADCAST.subscribe();
        while rx.recv().await.is_ok() {
            let new_config = crate::keybindings::effective_bindings();
            *engine.read().borrow_mut() = crate::keybindings::engine_for(&new_config);
            push_reserved_key_overrides_to_js();
            tracing::debug!("Keybinding engine rebuilt after config change");
        }
    });
}
