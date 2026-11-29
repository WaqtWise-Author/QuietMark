//! Production fixed-mode policy with only the native OS probe substituted.
use dioxus::prelude::*;
pub use quietmark_config::{ColorTheme, Theme};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    OnceLock,
};
mod dark_light {
    pub enum Mode {
        Light,
        Dark,
    }
}
static DARK: AtomicBool = AtomicBool::new(true);
static PROBES: AtomicUsize = AtomicUsize::new(0);
fn detect_system_mode() -> Option<dark_light::Mode> {
    PROBES.fetch_add(1, Ordering::SeqCst);
    Some(if DARK.load(Ordering::SeqCst) {
        dark_light::Mode::Dark
    } else {
        dark_light::Mode::Light
    })
}
include!(concat!(env!("OUT_DIR"), "/theme_policy.rs"));

// Palette preview and config events are unrelated native services for the SSR
// controls. The selector and preferences markup/event handlers are production.
pub fn preview_theme(_: ColorTheme) {}
pub fn clear_theme_preview() {}
pub fn use_color_theme(theme: Signal<Theme>) -> Memo<ColorTheme> {
    use_memo(move || match fixed_theme(theme()) {
        Theme::Dark => ColorTheme::Dark,
        _ => ColorTheme::Light,
    })
}

#[test]
fn legacy_mode_is_resolved_once_and_explicit_choices_ignore_the_os() {
    assert_eq!(fixed_theme(Theme::Light), Theme::Light);
    assert_eq!(fixed_theme(Theme::Dark), Theme::Dark);
    assert_eq!(PROBES.load(Ordering::SeqCst), 0);
    assert_eq!(fixed_theme(Theme::Auto), Theme::Dark);
    DARK.store(false, Ordering::SeqCst);
    assert_eq!(fixed_theme(Theme::Auto), Theme::Dark);
    assert_eq!(resolve_theme(Theme::Dark), ResolvedTheme::Dark);
    assert_eq!(resolve_theme(Theme::Light), ResolvedTheme::Light);
    assert_eq!(PROBES.load(Ordering::SeqCst), 1);
}
