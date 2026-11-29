//! Current document zoom; saved default preferences are owned by configuration.
use dioxus::prelude::*;

use crate::config::{normalize_content_zoom, DEFAULT_ZOOM_LEVEL, ZOOM_STEP};
use crate::state::AppState;

impl AppState {
    /// Zoom the content area in by one step.
    pub fn zoom_in(&mut self) {
        self.step_zoom(ZOOM_STEP);
    }

    /// Zoom the content area out by one step.
    pub fn zoom_out(&mut self) {
        self.step_zoom(-ZOOM_STEP);
    }

    /// Restore the content area to its neutral zoom level.
    pub fn zoom_reset(&mut self) {
        self.zoom_level.set(DEFAULT_ZOOM_LEVEL);
    }

    /// Move the content zoom by `delta`, normalizing before and after so the
    /// level stays on the 0.1 grid even if it drifted.
    fn step_zoom(&mut self, delta: f64) {
        let current = normalize_content_zoom(*self.zoom_level.read());
        self.zoom_level.set(normalize_content_zoom(current + delta));
    }

    /// Same-path tabs still have different view revisions. Reject stale events
    /// before consulting the path or updating the active zoom.
    pub fn apply_view_wheel_zoom(
        &mut self,
        revision: Option<usize>,
        file: &str,
        zoom_in: bool,
    ) -> Option<f64> {
        if revision != Some(*self.reload_trigger.peek()) {
            return None;
        }
        self.apply_wheel_zoom(file, zoom_in)
    }

    /// Apply a wheel request only to the document that was on screen when it
    /// was made. Queued events from a previous tab must not zoom the new one.
    /// Return the actual clamped level, including when already at a limit.
    pub fn apply_wheel_zoom(&mut self, file: &str, zoom_in: bool) -> Option<f64> {
        let document = self.document.read();
        if document.is_empty()
            || !document
                .file()
                .is_some_and(|path| path.to_string_lossy() == file)
        {
            return None;
        }
        drop(document);
        if zoom_in {
            self.zoom_in();
        } else {
            self.zoom_out();
        }
        Some(*self.zoom_level.peek())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Document, DocumentContent, Unreadable};

    fn with_state(f: impl FnOnce(AppState)) {
        fn app() -> Element {
            rsx! {}
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut state = AppState::default();
            state.document.set(Document::new("reading.md"));
            f(state);
        });
    }

    #[test]
    fn wheel_changes_current_zoom_in_both_directions_on_the_existing_grid() {
        with_state(|mut state| {
            assert_eq!(state.apply_wheel_zoom("reading.md", true), Some(1.1));
            assert_eq!(state.apply_wheel_zoom("reading.md", true), Some(1.2));
            assert_eq!(state.apply_wheel_zoom("reading.md", false), Some(1.1));
            assert_eq!(state.apply_wheel_zoom("reading.md", false), Some(1.0));
        });
    }

    #[test]
    fn repeated_wheel_requests_respect_limits_and_still_report_the_actual_level() {
        with_state(|mut state| {
            for _ in 0..100 {
                state.apply_wheel_zoom("reading.md", true);
            }
            assert_eq!(state.apply_wheel_zoom("reading.md", true), Some(5.0));
            for _ in 0..100 {
                state.apply_wheel_zoom("reading.md", false);
            }
            assert_eq!(state.apply_wheel_zoom("reading.md", false), Some(0.5));
            state.zoom_reset();
            assert_eq!(*state.zoom_level.read(), 1.0);
        });
    }

    #[test]
    fn requests_for_an_old_tab_do_not_change_the_active_document() {
        with_state(|mut state| {
            state.zoom_level.set(1.7);
            assert_eq!(state.apply_wheel_zoom("previous.md", true), None);
            assert_eq!(*state.zoom_level.read(), 1.7);
            state.document.set(Document::new("next.md"));
            assert_eq!(state.apply_wheel_zoom("reading.md", false), None);
            assert_eq!(*state.zoom_level.read(), 1.7);
        });
    }

    #[test]
    fn delayed_events_for_same_file_cannot_zoom_a_duplicate_or_reloaded_view() {
        with_state(|mut state| {
            state.reload_trigger.set(4);
            assert_eq!(
                state.apply_view_wheel_zoom(Some(4), "reading.md", true),
                Some(1.1)
            );
            state.reload_trigger.set(5);
            state.zoom_level.set(1.7);
            assert_eq!(
                state.apply_view_wheel_zoom(Some(4), "reading.md", true),
                None
            );
            assert_eq!(state.apply_view_wheel_zoom(None, "reading.md", true), None);
            assert_eq!(*state.zoom_level.read(), 1.7);
            assert_eq!(
                state.apply_view_wheel_zoom(Some(5), "reading.md", false),
                Some(1.6)
            );
            state.reload_trigger.set(6);
            assert_eq!(
                state.apply_view_wheel_zoom(Some(5), "reading.md", true),
                None
            );
        });
    }

    #[test]
    fn welcome_and_unreadable_documents_ignore_wheel_requests() {
        with_state(|mut state| {
            state.document.set(Document::default());
            assert_eq!(state.apply_wheel_zoom("reading.md", true), None);
            state.document.set(Document {
                content: DocumentContent::FileError("reading.md".into(), Unreadable::Missing),
                ..Default::default()
            });
            assert_eq!(state.apply_wheel_zoom("reading.md", true), None);
            assert_eq!(*state.zoom_level.read(), 1.0);
        });
    }
}
