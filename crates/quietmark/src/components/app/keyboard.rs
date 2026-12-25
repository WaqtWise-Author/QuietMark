use dioxus::document;
use dioxus::prelude::*;

use crate::keybindings::dispatcher::{content_cursor_eval, dispatch_action};
use crate::keybindings::{action_for_key, Action, Modifiers};
use crate::state::AppState;

/// A key press as `frontend/src/keyboard-interceptor.ts` reports it.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeyEventData {
    key: String,
    modifiers: u32,
    repeat: bool,
    /// Whether the key was typed into the search field.
    #[serde(default)]
    in_search_field: bool,
}

/// Maximum readiness-poll attempts for the JS keyboard API before giving up.
///
/// The interceptor ships inside the multi-megabyte renderer bundle, which a
/// cold WebView2 start can spend several seconds parsing. Each attempt sleeps
/// 50 ms, so 200 is about 10 s.
const JS_KEYBOARD_READY_MAX_RETRIES: u32 = 200;

/// Hear the keys the page reports and run the shortcut each one is.
pub(super) fn setup_keyboard(mut state: AppState) {
    // Spawned from use_hook so it starts exactly once.
    use_hook(move || {
        spawn(async move {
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

            // If JS initialization fails (timeout), recv returns Err immediately and
            // the loop never starts. Log a warning so the issue is diagnosable.
            let mut received_any = false;
            while let Ok(data) = eval.recv::<KeyEventData>().await {
                received_any = true;
                let modifiers = Modifiers::from_bits_truncate(data.modifiers);
                let plain_escape = data.key == "Escape" && modifiers.is_empty();
                // Holding Escape after leaving full screen must not dismiss
                // another layer in the restored window as well.
                if plain_escape && data.repeat {
                    continue;
                }
                // Full-screen Escape belongs to the native window, regardless
                // of the focused field or open Contents.
                if plain_escape && *state.distraction_free_full_screen.peek() {
                    state.exit_distraction_free_full_screen();
                    super::close_context_menu();
                    state.close_sidebar_context_menu();
                    content_cursor_eval("clearCursor");
                    continue;
                }

                match action_for_key(&data.key, modifiers, data.in_search_field) {
                    // Holding the key must not flash in and out.
                    Some(Action::WindowToggleDistractionFreeFullScreen) if data.repeat => {}
                    // Everything over the document, and the cursor in the
                    // page itself: Escape drops both.
                    Some(Action::Cancel) => {
                        state.dismiss_overlays();
                        super::close_context_menu();
                        state.close_sidebar_context_menu();
                        content_cursor_eval("clearCursor");
                    }
                    Some(action) => dispatch_action(&action, state),
                    None => {}
                }
            }
            if !received_any {
                tracing::warn!("The page's keyboard interceptor failed to initialize");
            }
        });
    });
}
