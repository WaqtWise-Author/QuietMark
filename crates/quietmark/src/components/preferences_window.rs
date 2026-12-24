use dioxus::prelude::*;
#[path = "preferences_window/diagnostics.rs"]
mod diagnostics;

use crate::components::content::PreferencesView;
use crate::config::CONFIG;
use crate::events::THEME_MODE_CHANGED;
use crate::hooks::viewer_window::{spawn_viewer_init, use_theme_dispatch};
use crate::theme::Theme;
use crate::window::preferences::PreferencesSnapshot;
use tokio::sync::broadcast::error::RecvError;

/// Root of the preferences window.
///
/// Thin on purpose: the page itself is [`PreferencesView`], which is the same
/// component whichever window it is drawn in. All this adds is the window's
/// own theme, which has to be dispatched to the document because each window
/// paints its own `data-theme`.
#[component]
pub fn PreferencesWindow(snapshot: PreferencesSnapshot, theme: Theme) -> Element {
    diagnostics::use_preferences_diagnostics();
    crate::window::preferences::use_remember_size();
    // So that a shortcut recorded here on an Arabic keyboard is written down
    // as the letter the reading window will hear.
    use_hook(|| spawn_viewer_init("preferences", "setupLayoutKeys", Vec::new()));
    let config = use_signal(|| CONFIG.read().clone());
    crate::hooks::icon_size::use_icon_size(Some(config));
    let mut current_theme = use_signal(|| crate::theme::fixed_theme(theme));
    let opener = snapshot.window_id;
    // The mode belongs to the window this one was opened from, so it is
    // followed for as long as both are open.
    use_future(move || async move {
        let mut changes = THEME_MODE_CHANGED.subscribe();
        loop {
            match changes.recv().await {
                Ok((window, mode)) if window == opener => {
                    let mode = crate::theme::fixed_theme(mode);
                    if *current_theme.peek() != mode {
                        current_theme.set(mode);
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => break,
            }
        }
    });
    use_theme_dispatch(current_theme);

    rsx! {
        div {
            class: "preferences-window",
            div {
                class: "window-bar",
                onmousedown: move |event| crate::components::window_bar::drag_window(&event),
                span { class: "window-bar-title", {crate::text::t!("preferences.window_title").to_string()} }
                crate::components::window_bar::WindowButtons { maximizable: false }
            }
            PreferencesView { snapshot, config, current_theme }
        }
    }
}
