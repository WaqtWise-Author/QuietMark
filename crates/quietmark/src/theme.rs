//! Fixed light/dark modes and a one-time migration of legacy Auto preferences.
//! The mode picks the interface's palette, Beam light or Beam dark; the
//! document's own palette is configured separately for each mode.

use dioxus::prelude::*;
use std::sync::OnceLock;

pub use crate::config::{ColorTheme, Theme};

/// A [`Theme`] with `Auto` already resolved: light mode or dark mode.
///
/// Which theme the page is read in is a separate choice, made for each mode in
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

/// The palette the interface wears in a fixed mode. Only the page can be read
/// in another theme; everything around it is always Beam.
pub fn interface_theme(theme: Theme) -> ColorTheme {
    match resolve_theme(theme) {
        ResolvedTheme::Light => ColorTheme::LightBeam,
        ResolvedTheme::Dark => ColorTheme::DarkBeam,
    }
}

/// The palette the page is read in, in a fixed mode. A legacy `Auto` value is
/// frozen once.
///
/// The two slots are unconstrained — a light theme is a valid choice for dark
/// mode — so nothing here assumes the answer matches the mode it came from.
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

/// Paint a window: Beam for the interface, the reading theme for the page.
///
/// The root carries both, so a page that has not been drawn yet finds the
/// reading theme there; every `[data-page]` element already drawn takes it at
/// once. The event names the reading theme, because what listens to it is
/// what the page is made of: diagrams, embeds, pictures.
pub(crate) fn theme_update_script(interface: ColorTheme, page: ColorTheme) -> String {
    let interface = interface.as_str();
    let page = page.as_str();
    format!(
        "document.documentElement.setAttribute('data-theme', '{interface}'); \
         document.documentElement.setAttribute('data-page-theme', '{page}'); \
         document.querySelectorAll('[data-page]').forEach(element => element.setAttribute('data-theme', '{page}')); \
         document.dispatchEvent(new CustomEvent('quietmark:theme-changed', {{ detail: '{page}' }}));"
    )
}

/// The reading theme to paint the page in right now, as a signal.
///
/// The window's fixed mode or a configured palette can change it.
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
    fn the_interface_is_beam_in_both_modes() {
        assert_eq!(interface_theme(Theme::Light), ColorTheme::LightBeam);
        assert_eq!(interface_theme(Theme::Dark), ColorTheme::DarkBeam);
    }

    #[test]
    fn the_page_theme_is_painted_apart_from_the_interface() {
        let script = theme_update_script(ColorTheme::DarkBeam, ColorTheme::Dark);
        assert!(script.contains("setAttribute('data-theme', 'dark_beam')"));
        assert!(script.contains("setAttribute('data-page-theme', 'dark')"));
        assert!(script.contains("detail: 'dark'"));
    }

    #[test]
    fn explicit_preferences_do_not_consult_the_system() {
        assert_eq!(resolve_theme(Theme::Light), ResolvedTheme::Light);
        assert_eq!(resolve_theme(Theme::Dark), ResolvedTheme::Dark);
    }
}
