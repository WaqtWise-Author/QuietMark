//! Per-window distraction-free reading, independent of saved width.

use dioxus::prelude::*;

use crate::state::{AppState, FocusedPanel};

impl AppState {
    /// Whether anything is open over the document for Escape to put away.
    ///
    /// The content cursor counts too, but it lives in the page; the key
    /// handler asks the page about it separately.
    pub fn has_overlays(&self) -> bool {
        *self.palette_open.read()
            || *self.contents_open.read()
            || *self.search_open.read()
            || *self.left_hover_active.read()
            || self.highlight_card.read().is_some()
            || *self.focused_panel.read() != FocusedPanel::Content
    }

    pub fn toggle_distraction_free_full_screen(&mut self) {
        if *self.distraction_free_full_screen.peek() {
            self.exit_distraction_free_full_screen();
        } else if !self.document.read().is_empty() {
            self.dismiss_overlays();
            self.close_sidebar_context_menu();
            self.distraction_free_full_screen.set(true);
        }
    }

    pub fn exit_distraction_free_full_screen(&mut self) {
        if *self.distraction_free_full_screen.peek() {
            self.dismiss_overlays();
            self.distraction_free_full_screen.set(false);
        }
    }

    pub fn content_uses_full_width(&self) -> bool {
        *self.distraction_free_full_screen.read() || *self.content_full_width.read()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Document, FocusedPanel, PersistedState};
    use dioxus::desktop::tao::dpi::LogicalSize;

    fn with_state(f: impl FnOnce(AppState)) {
        fn app() -> Element {
            rsx! {}
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut state = AppState::default();
            state.document.set(Document::new(r"C:\notes\reading.md"));
            state.size.set(LogicalSize::new(4000, 1000));
            f(state);
        });
    }

    #[test]
    fn full_screen_preserves_saved_width_sidebar_and_zoom() {
        for full_width in [false, true] {
            with_state(|mut state| {
                state.content_full_width.set(full_width);
                state.sidebar.write().pinned = true;
                state.sidebar.write().width = 300.0;
                state.zoom_level.set(1.25);
                let before = PersistedState::from(&state);
                state.toggle_distraction_free_full_screen();
                assert!(state.content_uses_full_width());
                let chrome = state.visible_chrome();
                assert!(!chrome.rail && !chrome.panel && !chrome.gutter && !chrome.trace);
                let during = PersistedState::from(&state);
                assert_eq!(during.content_full_width, before.content_full_width);
                assert_eq!(during.sidebar_pinned, before.sidebar_pinned);
                assert_eq!(during.sidebar_width, before.sidebar_width);
                assert_eq!(during.zoom_level, before.zoom_level);
                state.toggle_distraction_free_full_screen();
                assert_eq!(state.content_uses_full_width(), full_width);
                assert_eq!(*state.zoom_level.read(), 1.25);
            });
        }
    }

    #[test]
    fn entering_dismisses_overlays_and_gives_keys_back_to_the_document() {
        with_state(|mut state| {
            state.palette_open.set(true);
            state.search_open.set(true);
            state.contents_open.set(true);
            state.left_hover_active.set(true);
            state.focused_panel.set(FocusedPanel::Panel);
            state.toggle_distraction_free_full_screen();
            assert!(!state.has_overlays());
            assert_eq!(*state.focused_panel.read(), FocusedPanel::Content);
            assert!(!state.panel_is_showing());
        });
    }

    #[test]
    fn following_a_link_keeps_full_screen_and_search_does_not_bring_chrome_back() {
        with_state(|mut state| {
            state.toggle_distraction_free_full_screen();
            state.document.set(Document::new(r"C:\notes\next.md"));
            state.search_open.set(true);
            assert!(*state.distraction_free_full_screen.read());
            assert!(!state.visible_chrome().panel);
            assert!(!state.visible_chrome().rail);
            state.dismiss_overlays();
            assert!(*state.distraction_free_full_screen.read());
            state.exit_distraction_free_full_screen();
            assert!(!*state.distraction_free_full_screen.read());
        });
    }

    #[test]
    fn exiting_full_screen_dismisses_contents_search_and_palette() {
        with_state(|mut state| {
            state.toggle_distraction_free_full_screen();
            state.contents_open.set(true);
            state.contents_cursor.set(Some("chapter".to_string()));
            state.search_open.set(true);
            state.palette_open.set(true);
            state.exit_distraction_free_full_screen();
            assert!(!*state.distraction_free_full_screen.read());
            assert!(!state.has_overlays());
            assert_eq!(*state.contents_cursor.read(), None);
            assert_eq!(*state.focused_panel.read(), FocusedPanel::Content);
        });
    }

    #[test]
    fn requesting_the_panel_explicitly_leaves_full_screen() {
        with_state(|mut state| {
            state.toggle_distraction_free_full_screen();
            state.show_panel();
            assert!(!*state.distraction_free_full_screen.read());
            assert!(state.panel_is_showing());
        });
    }

    #[test]
    fn there_is_no_full_screen_reading_on_the_welcome_page() {
        with_state(|mut state| {
            state.document.set(Document::default());
            state.toggle_distraction_free_full_screen();
            assert!(!*state.distraction_free_full_screen.read());
        });
    }
}
