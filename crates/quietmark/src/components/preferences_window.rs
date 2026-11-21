use dioxus::prelude::*;
#[path = "preferences_window/diagnostics.rs"]
mod diagnostics;

use crate::components::content::PreferencesView;
use crate::config::CONFIG;
use crate::hooks::viewer_window::use_theme_dispatch;
use crate::theme::Theme;
use crate::window::preferences::PreferencesSnapshot;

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
    let config = use_signal(|| CONFIG.read().clone());
    crate::hooks::icon_size::use_icon_size(Some(config));
    let mut current_theme = use_signal(|| crate::theme::fixed_theme(theme));
    let mut last_default = use_signal(|| config.peek().theme.default_theme);
    // Keep the opener's mode at launch. Preview an edited default immediately,
    // without waiting for the debounced disk save and its broadcast.
    use_effect(move || {
        let mode = config.read().theme.default_theme;
        if *last_default.peek() != mode {
            last_default.set(mode);
            current_theme.set(crate::theme::fixed_theme(mode));
        }
    });
    use_theme_dispatch(current_theme);

    rsx! {
        div {
            class: "preferences-window",
            PreferencesView { snapshot, config }
        }
    }
}
