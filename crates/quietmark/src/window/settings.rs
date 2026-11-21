use dioxus::prelude::*;
use std::path::PathBuf;

use crate::config::{
    normalize_content_zoom, normalize_sidebar_zoom, NewWindowBehavior, StartupBehavior, CONFIG,
};
use crate::state::PersistedState;
use crate::theme::Theme;
use crate::window::main::get_last_focused_window_state;

// ============================================================================
// Preference Types
// ============================================================================

pub struct ThemePreference {
    pub theme: Theme,
}

pub struct DirectoryPreference {
    pub directory: Option<PathBuf>,
}

pub struct SidebarPreference {
    pub pinned: bool,
    pub width: f64,
    pub show_all_files: bool,
    pub zoom_level: f64,
}

pub struct ZoomPreference {
    pub zoom_level: f64,
}

// ============================================================================
// Helper Functions
// ============================================================================

fn choose_by_behavior<T>(
    is_first_window: bool,
    on_startup: StartupBehavior,
    on_new_window: NewWindowBehavior,
    default: impl FnOnce() -> T,
    last: impl FnOnce() -> T,
) -> T {
    if is_first_window {
        match on_startup {
            StartupBehavior::Default => default(),
            StartupBehavior::LastClosed => last(),
        }
    } else {
        match on_new_window {
            NewWindowBehavior::Default => default(),
            NewWindowBehavior::LastFocused => last(),
        }
    }
}

/// Resolve a preference by trying the last focused window's AppState first,
/// falling back to PersistedState.
///
/// **Fallback chain:** last focused window's `AppState` → `PersistedState` (state.json)
fn resolve_from_state_or_persisted<T>(
    from_state: impl FnOnce(&crate::state::AppState) -> T,
    from_persisted: impl FnOnce(&PersistedState) -> T,
) -> T {
    if let Some(state) = get_last_focused_window_state() {
        from_state(&state)
    } else {
        from_persisted(&PersistedState::load())
    }
}

// ============================================================================
// Public API
// ============================================================================

pub fn get_theme_preference(is_first_window: bool) -> ThemePreference {
    let cfg = CONFIG.read();
    let theme = choose_by_behavior(
        is_first_window,
        cfg.theme.on_startup,
        cfg.theme.on_new_window,
        || cfg.theme.default_theme,
        || {
            resolve_from_state_or_persisted(
                |state| *state.current_theme.read(),
                |persisted| persisted.theme,
            )
        },
    );
    ThemePreference {
        theme: crate::theme::fixed_theme(theme),
    }
}

/// The temporary roots the first window starts with.
///
/// Only the first window has any: it is restoring a session. Later windows
/// are opened by a command that already says which folders it wants, so
/// there is nothing here for them.
///
/// Places are not included — they are the bookmarks, and every window starts
/// with all of them.
pub fn get_startup_roots() -> Vec<PathBuf> {
    let cfg = CONFIG.read();
    match cfg.directory.on_startup {
        StartupBehavior::Default => Vec::new(),
        StartupBehavior::LastClosed => resolve_from_state_or_persisted(
            |state| state.sidebar.read().roots.temps().to_vec(),
            |persisted| persisted.temporary_roots(),
        ),
    }
}

/// Where the file tree starts.
///
/// Only the first window resolves one: it is restoring a session, so it
/// takes the directory the last window was reading if session restoration
/// is chosen, or no directory. Every later window is opened by a command that already says
/// which folders it wants — Cmd+N the places alone, Cmd+Shift+N this
/// window's temporary roots too, opening a file its parent — so there is
/// nothing here for it to guess.
pub fn get_directory_preference(is_first_window: bool) -> DirectoryPreference {
    if !is_first_window {
        return DirectoryPreference { directory: None };
    }

    let cfg = CONFIG.read();
    let directory: Option<PathBuf> = match cfg.directory.on_startup {
        StartupBehavior::Default => None,
        StartupBehavior::LastClosed => resolve_from_state_or_persisted(
            |state| state.sidebar.read().primary_root().cloned(),
            |persisted| persisted.directory.clone(),
        ),
    };
    DirectoryPreference { directory }
}

pub fn get_sidebar_preference(is_first_window: bool) -> SidebarPreference {
    let cfg = CONFIG.read();
    let pref = choose_by_behavior(
        is_first_window,
        cfg.sidebar.on_startup,
        cfg.sidebar.on_new_window,
        || SidebarPreference {
            pinned: cfg.sidebar.default_pinned,
            width: cfg.sidebar.default_width,
            show_all_files: cfg.sidebar.default_show_all_files,
            zoom_level: cfg.sidebar.default_zoom_level,
        },
        || {
            resolve_from_state_or_persisted(
                |state| {
                    let sidebar = state.sidebar.read();
                    SidebarPreference {
                        pinned: sidebar.pinned,
                        width: sidebar.width,
                        show_all_files: sidebar.show_all_files,
                        zoom_level: sidebar.zoom_level,
                    }
                },
                |persisted| SidebarPreference {
                    pinned: persisted.sidebar_pinned,
                    width: persisted.sidebar_width,
                    show_all_files: persisted.sidebar_show_all_files,
                    zoom_level: persisted.sidebar_zoom_level,
                },
            )
        },
    );
    // Normalize zoom level to valid range with 0.1 step
    SidebarPreference {
        zoom_level: normalize_sidebar_zoom(pref.zoom_level),
        ..pref
    }
}

/// Resolve the content full-width preference.
///
/// Unlike theme/sidebar/directory, this has no `Config` default or startup/new-window
/// behavior setting — it simply follows the last focused window, falling back to
/// `PersistedState` (state.json) so it survives across app restarts.
pub fn get_content_full_width_preference() -> bool {
    resolve_from_state_or_persisted(
        |state| *state.content_full_width.read(),
        |persisted| persisted.content_full_width,
    )
}

pub fn get_zoom_preference(is_first_window: bool) -> ZoomPreference {
    let cfg = CONFIG.read();
    let zoom_level = choose_by_behavior(
        is_first_window,
        cfg.zoom.on_startup,
        cfg.zoom.on_new_window,
        || cfg.zoom.default_zoom_level,
        || {
            resolve_from_state_or_persisted(
                |state| *state.zoom_level.read(),
                |persisted| persisted.zoom_level,
            )
        },
    );
    // Normalize to 0.1 step grid and clamp to safe range
    ZoomPreference {
        zoom_level: normalize_content_zoom(zoom_level),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choose_by_behavior_startup_default() {
        let result = choose_by_behavior(
            true,
            StartupBehavior::Default,
            NewWindowBehavior::LastFocused,
            || "default_value",
            || "last_value",
        );
        assert_eq!(result, "default_value");
    }

    #[test]
    fn test_choose_by_behavior_startup_last_closed() {
        let result = choose_by_behavior(
            true,
            StartupBehavior::LastClosed,
            NewWindowBehavior::Default,
            || "default_value",
            || "last_value",
        );
        assert_eq!(result, "last_value");
    }

    #[test]
    fn test_choose_by_behavior_new_window_default() {
        let result = choose_by_behavior(
            false,
            StartupBehavior::LastClosed,
            NewWindowBehavior::Default,
            || "default_value",
            || "last_value",
        );
        assert_eq!(result, "default_value");
    }

    #[test]
    fn test_choose_by_behavior_new_window_last_focused() {
        let result = choose_by_behavior(
            false,
            StartupBehavior::Default,
            NewWindowBehavior::LastFocused,
            || "default_value",
            || "last_value",
        );
        assert_eq!(result, "last_value");
    }

    #[test]
    fn test_get_theme_preference_first_window() {
        let result = get_theme_preference(true);
        // Should return a ThemePreference
        assert!(matches!(
            result.theme,
            Theme::Auto | Theme::Light | Theme::Dark
        ));
    }

    #[test]
    fn test_get_theme_preference_new_window() {
        let result = get_theme_preference(false);
        // Should return a ThemePreference
        assert!(matches!(
            result.theme,
            Theme::Auto | Theme::Light | Theme::Dark
        ));
    }

    #[test]
    fn test_get_directory_preference_first_window() {
        let result = get_directory_preference(true);
        // Should return a DirectoryPreference (directory may be None)
        // We only check that it returns successfully
        let _ = result.directory;
    }

    #[test]
    fn test_get_directory_preference_new_window() {
        let result = get_directory_preference(false);
        // Should return a DirectoryPreference (directory may be None)
        // We only check that it returns successfully
        let _ = result.directory;
    }

    #[test]
    fn test_get_sidebar_preference_first_window() {
        let result = get_sidebar_preference(true);
        // Should return a SidebarPreference
        assert!(result.width > 0.0);
    }

    #[test]
    fn test_get_sidebar_preference_new_window() {
        let result = get_sidebar_preference(false);
        // Should return a SidebarPreference
        assert!(result.width > 0.0);
    }

    #[test]
    fn test_get_zoom_preference_first_window() {
        let result = get_zoom_preference(true);
        assert!(result.zoom_level > 0.0);
    }

    #[test]
    fn test_get_zoom_preference_new_window() {
        let result = get_zoom_preference(false);
        assert!(result.zoom_level > 0.0);
    }

}
