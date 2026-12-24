use dioxus::prelude::*;
use std::path::PathBuf;

use crate::config::{normalize_content_zoom, normalize_sidebar_zoom};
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

// A window opens as the last one was left. There is nothing to choose: the
// first window restores what was last closed, and a second one takes after the
// window it was opened from.

pub fn get_theme_preference() -> ThemePreference {
    let theme = resolve_from_state_or_persisted(
        |state| *state.current_theme.read(),
        |persisted| persisted.theme,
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
    resolve_from_state_or_persisted(
        |state| state.sidebar.read().roots.temps().to_vec(),
        |persisted| persisted.temporary_roots(),
    )
}

/// Where the file tree starts.
///
/// Only the first window resolves one: it is restoring a session, so it
/// takes the directory the last window was reading. Every later window is
/// opened by a command that already says which folders it wants — Cmd+N the
/// places alone, Cmd+Shift+N this window's temporary roots too, opening a file
/// its parent — so there is nothing here for it to guess.
pub fn get_directory_preference(is_first_window: bool) -> DirectoryPreference {
    let directory = is_first_window
        .then(|| {
            resolve_from_state_or_persisted(
                |state| state.sidebar.read().primary_root().cloned(),
                |persisted| persisted.directory.clone(),
            )
        })
        .flatten();
    DirectoryPreference { directory }
}

pub fn get_sidebar_preference() -> SidebarPreference {
    let pref = resolve_from_state_or_persisted(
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
    );
    // Normalize zoom level to valid range with 0.1 step
    SidebarPreference {
        zoom_level: normalize_sidebar_zoom(pref.zoom_level),
        ..pref
    }
}

pub fn get_content_full_width_preference() -> bool {
    resolve_from_state_or_persisted(
        |state| *state.content_full_width.read(),
        |persisted| persisted.content_full_width,
    )
}

pub fn get_zoom_preference() -> ZoomPreference {
    let zoom_level = resolve_from_state_or_persisted(
        |state| *state.zoom_level.read(),
        |persisted| persisted.zoom_level,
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
    fn what_a_window_opens_with_is_always_usable() {
        assert_ne!(get_theme_preference().theme, Theme::Auto);
        assert!(get_sidebar_preference().width > 0.0);
        assert!(get_zoom_preference().zoom_level > 0.0);
    }

    #[test]
    fn only_the_first_window_restores_a_folder() {
        assert_eq!(get_directory_preference(false).directory, None);
    }
}
