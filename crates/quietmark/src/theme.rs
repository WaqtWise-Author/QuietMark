//! Fixed light/dark modes and a one-time migration of legacy Auto preferences.
//! Palette preview and configured light/dark colour slots remain independent.

use dioxus::prelude::*;
use std::sync::{LazyLock, OnceLock};

pub use crate::config::{ColorTheme, Theme};

/// A [`Theme`] with `Auto` already resolved: light mode or dark mode.
///
/// Which of GitHub's themes each mode paints is a separate choice, made in
/// the configuration and applied by [`resolve_color_theme`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ResolvedTheme {
    #[default]
    Light,
    Dark,
}

/// Freeze the old Auto preference to the startup system appearance. There is
/// no OS-theme event subscription; explicit choices never query the system.
pub fn fixed_theme(theme: Theme) -> Theme {
    if theme != Theme::Auto {
        return theme;
    }
    static LEGACY_MODE: OnceLock<Theme> = OnceLock::new();
    *LEGACY_MODE.get_or_init(|| {
        Theme::Auto.explicit(matches!(detect_system_mode(), Some(dark_light::Mode::Dark)))
    })
}

pub fn resolve_theme(theme: Theme) -> ResolvedTheme {
    match fixed_theme(theme) {
        Theme::Dark => ResolvedTheme::Dark,
        _ => ResolvedTheme::Light,
    }
}

/// The palette a fixed mode paints. A legacy `Auto` value is frozen once.
///
/// The two slots are unconstrained — a light theme is a valid choice for dark
/// mode, as it is on GitHub — so nothing here assumes the answer matches the
/// mode it came from.
pub fn resolve_color_theme(theme: Theme) -> ColorTheme {
    color_theme_for(resolve_theme(theme))
}

fn color_theme_for(mode: ResolvedTheme) -> ColorTheme {
    let config = crate::config::CONFIG.read();
    match mode {
        ResolvedTheme::Light => config.theme.light_theme,
        ResolvedTheme::Dark => config.theme.dark_theme,
    }
}

/// A theme being tried out from the preferences.
///
/// Picking a theme there is a choice about what the app looks like, and a
/// swatch can only say so much, so the window wears the theme while the
/// reader considers it. It outranks the mode — the point is to see a dark
/// theme from light mode — and it lives as long as the unsaved edit that
/// chose it: [`clear_theme_preview`] when the mode is changed or when the
/// preferences page is left.
static PREVIEW_THEME: LazyLock<GlobalSignal<Option<ColorTheme>>> =
    LazyLock::new(|| Signal::global(|| None));

/// Wear `theme` until the preview is cleared.
pub fn preview_theme(theme: ColorTheme) {
    *PREVIEW_THEME.write() = Some(theme);
}

/// Go back to the theme the configuration asks for.
pub fn clear_theme_preview() {
    if PREVIEW_THEME.read().is_some() {
        *PREVIEW_THEME.write() = None;
    }
}

/// Paint the window even when it has no Markdown renderer or theme listener.
/// Viewer scripts receive the event after the shared CSS tokens have updated.
pub(crate) fn theme_update_script(theme: ColorTheme) -> String {
    let name = theme.as_str();
    format!(
        "document.documentElement.setAttribute('data-theme', '{name}'); \
         document.dispatchEvent(new CustomEvent('quietmark:theme-changed', {{ detail: '{name}' }}));"
    )
}

/// The theme to paint right now, as a signal.
///
/// A preview, the window's fixed mode, or a configured palette can change it.
/// Configuration lives behind a lock, so saves are observed via a broadcast.
pub fn use_color_theme(current_theme: Signal<Theme>) -> Memo<ColorTheme> {
    let mut config_revision = use_signal(|| 0u32);

    use_future(move || async move {
        let mut receiver = crate::config::CONFIG_CHANGED_BROADCAST.subscribe();
        while receiver.recv().await.is_ok() {
            *config_revision.write() += 1;
        }
    });

    use_memo(move || {
        if let Some(preview) = *PREVIEW_THEME.read() {
            return preview;
        }
        // Read so that a save re-runs the memo; the value itself says nothing.
        config_revision();
        color_theme_for(resolve_theme(current_theme()))
    })
}

/// How long to wait for the system appearance probe before assuming Light.
const SYSTEM_MODE_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(100);

/// Whether a probe thread is still waiting on the OS. At most one exists at
/// a time, so an unresponsive portal costs one stuck thread, not one per
/// window.
static SYSTEM_MODE_PROBE_IN_FLIGHT: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

fn detect_system_mode() -> Option<dark_light::Mode> {
    use std::sync::atomic::Ordering;

    if SYSTEM_MODE_PROBE_IN_FLIGHT
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        tracing::debug!("System appearance probe still pending; assuming Light");
        return None;
    }

    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        // catch_unwind so the in-flight flag is released even if the probe
        // panics; a failed send only means the caller already gave up waiting.
        let mode = std::panic::catch_unwind(|| dark_light::detect().ok())
            .ok()
            .flatten();
        SYSTEM_MODE_PROBE_IN_FLIGHT.store(false, Ordering::Release);
        let _ = tx.send(mode);
    });
    // `recv_timeout` also returns an error when the thread panicked, because
    // dropping the sender disconnects the channel.
    rx.recv_timeout(SYSTEM_MODE_PROBE_TIMEOUT).ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_preferences_do_not_consult_the_system() {
        assert_eq!(resolve_theme(Theme::Light), ResolvedTheme::Light);
        assert_eq!(resolve_theme(Theme::Dark), ResolvedTheme::Dark);
    }
}
