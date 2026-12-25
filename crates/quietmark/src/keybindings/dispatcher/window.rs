//! Opening another window on what this one shows.

use super::*;

/// Open a copy of this window beside it.
///
/// A duplicate is for reading the same thing two ways — the document, the
/// place in it, and the folders that were open to reach it — so it carries
/// all three, and the window's own look with them. Its own scroll position
/// is saved into the history first, which is what the copy then restores.
pub(super) fn duplicate_window(state: &mut AppState) {
    let anchor = *state.current_scroll_anchor.read();
    state.save_current_scroll_anchor(anchor);

    let document = state.document();
    let (temps, sidebar_pinned, sidebar_width, sidebar_show_all_files, sidebar_zoom_level) = {
        let sidebar = state.sidebar.read();
        (
            sidebar.roots.temps().to_vec(),
            sidebar.pinned,
            sidebar.width,
            sidebar.show_all_files,
            sidebar.zoom_level,
        )
    };

    let params = crate::window::CreateMainWindowConfigParams {
        directory: None,
        temps,
        theme: *state.current_theme.read(),
        content_full_width: *state.content_full_width.read(),
        sidebar_pinned,
        sidebar_width,
        sidebar_show_all_files,
        sidebar_zoom_level,
        zoom_level: *state.zoom_level.read(),
        ..crate::window::CreateMainWindowConfigParams::default()
    };
    crate::window::create_main_window_sync(&dioxus::desktop::window(), document, params);
}
