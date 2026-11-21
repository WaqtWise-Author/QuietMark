//! The active tab is projected into the existing viewer signals. Inactive
//! tabs retain documents/history/anchors without keeping hidden WebViews alive.

use super::AppState;
use crate::tabs::{TabId, Tabs};
use dioxus::desktop::tao::dpi::LogicalPosition;
use dioxus::desktop::tao::window::WindowId;
use dioxus::prelude::*;

impl AppState {
    pub fn initialize_tabs(&mut self, document: super::Document, zoom: f64) {
        self.tabs.set(Tabs::new(document.clone(), zoom));
        self.document.set(document);
    }

    pub fn snapshot_active_tab(&mut self) {
        let document = self.document();
        // During a rapid series of opens the next document may not have drawn
        // yet: its pending anchor, not the previous page's last report, wins.
        let anchor = self
            .pending_scroll_anchor
            .peek()
            .unwrap_or(*self.current_scroll_anchor.peek());
        let zoom = *self.zoom_level.peek();
        self.tabs.write().store_active(document, anchor, zoom);
    }

    pub(super) fn show_active_tab(&mut self) {
        let tab = self.tabs.peek().current().clone();
        self.dismiss_overlays();
        crate::components::content::close_context_menu();
        self.close_sidebar_context_menu();
        self.search_query.set(None);
        self.search_matches.write().clear();
        self.search_match_count.set(0);
        self.search_current_index.set(0);
        self.pending_scroll_fragment.set(None);
        self.headings.write().clear();
        self.rendered_source.set(None);
        self.reading_profile.set(None);
        self.pending_scroll_anchor.set(Some(tab.anchor));
        self.current_scroll_anchor.set(tab.anchor);
        self.scrolled_to_end.set(false);
        document::eval("document.querySelector('.zoom-feedback')?.classList.remove('is-visible');");
        self.zoom_level.set(tab.zoom);
        self.document.set(tab.document);
        self.reload_document();
    }

    pub fn select_tab(&mut self, id: TabId) {
        if self.tabs.peek().active == id
            || self.tabs.peek().get(id).is_none()
            || self.detaching_tabs.peek().contains(&id)
        {
            return;
        }
        self.keep_reading_position();
        self.snapshot_active_tab();
        let changed = self.tabs.write().select(id);
        if changed {
            self.show_active_tab();
            if let Some(file) = self.current_file() {
                self.reveal_in_roots(&file);
                self.record_visit(file);
            }
        }
    }

    pub fn duplicate_tab(&mut self, id: TabId) -> Option<TabId> {
        if self.detaching_tabs.peek().contains(&id) || self.tabs.peek().get(id).is_none() {
            return None;
        }
        self.snapshot_active_tab();
        // Check the freshly snapshotted document, not a stale model entry.
        self.tabs.peek().get(id)?.document.file()?;
        self.keep_reading_position();
        let duplicate = self.tabs.write().duplicate(id)?;
        self.show_active_tab();
        if let Some(file) = self.current_file() {
            self.reveal_in_roots(&file);
            self.record_visit(file);
        }
        Some(duplicate)
    }

    pub fn new_tab(&mut self) {
        self.keep_reading_position();
        self.snapshot_active_tab();
        let zoom = *self.zoom_level.peek();
        if self.detaching_tabs.peek().is_empty() {
            self.tabs.write().welcome(zoom);
        } else {
            self.tabs.write().fresh_welcome(zoom);
        }
        self.show_active_tab();
    }

    pub fn step_tab(&mut self, direction: isize) {
        let tabs = self.tabs.peek();
        let next = tabs.keyboard_target(tabs.active, &self.detaching_tabs.peek(), direction, false);
        drop(tabs);
        if let Some(id) = next {
            self.select_tab(id);
        }
    }

    pub fn close_tab(&mut self, id: TabId) {
        if self.detaching_tabs.peek().contains(&id) {
            return;
        }
        self.snapshot_active_tab();
        if self.tabs.peek().active == id {
            self.keep_reading_position();
        }
        let changed = self.tabs.write().close(id);
        self.detaching_tabs.write().retain(|pending| *pending != id);
        if changed {
            let pending = self.detaching_tabs.peek().clone();
            let mut tabs = self.tabs.write();
            if pending.contains(&tabs.active) {
                let active = tabs.active;
                if let Some(next) = tabs.keyboard_target(active, &pending, 1, false) {
                    tabs.select(next);
                } else {
                    let zoom = *self.zoom_level.peek();
                    tabs.fresh_welcome(zoom);
                }
            }
            drop(tabs);
            self.show_active_tab();
        }
    }

    pub fn close_other_tabs(&mut self, id: TabId) {
        if self.tabs.peek().get(id).is_none() || self.detaching_tabs.peek().contains(&id) {
            return;
        }
        self.select_tab(id);
        // Do not remove a tab that is being handed to a new window.
        let pending = self.detaching_tabs.peek().clone();
        self.tabs
            .write()
            .items
            .retain(|tab| tab.id == id || pending.contains(&tab.id));
    }

    pub fn move_tab(&mut self, id: TabId, target: TabId) {
        self.tabs.write().move_to(id, target);
    }

    /// Keep the source tab until the destination App mounts and acknowledges it.
    /// A failed native-window creation therefore cannot lose the document.
    pub fn detach_tab(&mut self, id: TabId, _position: Option<LogicalPosition<i32>>) {
        if self.detaching_tabs.peek().contains(&id) {
            return;
        }
        self.snapshot_active_tab();
        let Some(tab) = self.tabs.peek().get(id).cloned() else {
            return;
        };
        let desktop = dioxus::desktop::window();
        let sidebar = self.sidebar.peek();
        let params = crate::window::CreateMainWindowConfigParams {
            temps: sidebar.roots.temps().to_vec(),
            theme: *self.current_theme.peek(),
            content_full_width: *self.content_full_width.peek(),
            sidebar_pinned: sidebar.pinned,
            sidebar_width: sidebar.width,
            sidebar_show_all_files: sidebar.show_all_files,
            sidebar_zoom_level: sidebar.zoom_level,
            zoom_level: tab.zoom,
            transferred_from: Some((desktop.id(), id)),
            ..Default::default()
        };
        drop(sidebar);
        self.detaching_tabs.write().push(id);
        let mut document = tab.document;
        document.history.save_scroll_anchor(tab.anchor);
        crate::window::create_main_window_sync(&desktop, document, params);
        let mut pending = self.detaching_tabs;
        spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            // No destination acknowledgement: make the original usable again.
            // A very late destination leaves a copy rather than closing a tab
            // the reader may have resumed using in the meantime.
            if let Ok(mut pending) = pending.try_write() {
                pending.retain(|tab| *tab != id);
            }
        });
    }

    pub fn acknowledge_tab_transfer(source: Option<(WindowId, TabId)>) {
        if let Some((window_id, id)) = source {
            // A destination mounts in its own Dioxus runtime. Closing the
            // original tab must operate on the *source* reader's UI instead.
            let _ = crate::window::main::with_window_state(window_id, |mut state| {
                let pending = state.detaching_tabs.peek().contains(&id);
                if pending {
                    state.detaching_tabs.write().retain(|tab| *tab != id);
                    state.close_tab(id);
                }
            });
        }
    }
}
