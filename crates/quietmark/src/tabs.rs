//! Window-local document tabs. IDs survive reordering; each tab owns its history.

use crate::scroll_anchor::ScrollAnchor;
use crate::state::Document;
use std::path::Path;

pub type TabId = u64;

#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    pub id: TabId,
    pub document: Document,
    pub anchor: ScrollAnchor,
    pub zoom: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tabs {
    pub items: Vec<Tab>,
    pub active: TabId,
    next_id: TabId,
}

impl Tabs {
    pub fn new(document: Document, zoom: f64) -> Self {
        let anchor = document
            .history
            .current()
            .map(|entry| entry.scroll_anchor)
            .unwrap_or_default();
        Self {
            items: vec![Tab {
                id: 1,
                document,
                anchor,
                zoom,
            }],
            active: 1,
            next_id: 2,
        }
    }

    pub fn current(&self) -> &Tab {
        self.get(self.active)
            .expect("a tab set always has an active tab")
    }

    pub fn get(&self, id: TabId) -> Option<&Tab> {
        self.items.iter().find(|tab| tab.id == id)
    }

    pub fn store_active(&mut self, mut document: Document, anchor: ScrollAnchor, zoom: f64) {
        document.history.save_scroll_anchor(anchor);
        let id = self.active;
        if let Some(tab) = self.items.iter_mut().find(|tab| tab.id == id) {
            *tab = Tab {
                id,
                document,
                anchor,
                zoom,
            };
        }
    }

    /// Focus an existing file instead of creating a second copy in this window.
    pub fn open(&mut self, file: &Path, anchor: ScrollAnchor, zoom: f64) -> bool {
        if let Some(id) = self
            .items
            .iter()
            .find(|tab| tab.document.file() == Some(file))
            .map(|tab| tab.id)
        {
            return self.select(id);
        }
        // A Welcome tab is a placeholder, not an extra document to keep open.
        if self.current().document.file().is_none() {
            let id = self.active;
            let tab = self.items.iter_mut().find(|tab| tab.id == id).unwrap();
            tab.document = Document::new(file);
            tab.anchor = anchor;
            tab.zoom = zoom;
        } else {
            self.push(Document::new(file), anchor, zoom);
        }
        true
    }

    pub fn welcome(&mut self, zoom: f64) {
        if let Some(id) = self
            .items
            .iter()
            .find(|tab| tab.document.file().is_none())
            .map(|tab| tab.id)
        {
            self.active = id;
        } else {
            self.push(Document::default(), ScrollAnchor::TOP, zoom);
        }
    }

    pub fn fresh_welcome(&mut self, zoom: f64) {
        self.push(Document::default(), ScrollAnchor::TOP, zoom);
    }

    fn push(&mut self, document: Document, anchor: ScrollAnchor, zoom: f64) {
        let id = self.next_id;
        self.next_id += 1;
        self.items.push(Tab {
            id,
            document,
            anchor,
            zoom,
        });
        self.active = id;
    }

    pub fn select(&mut self, id: TabId) -> bool {
        if id == self.active || self.get(id).is_none() {
            return false;
        }
        self.active = id;
        true
    }

    /// Closing a background tab leaves the reader untouched; the last closes to Welcome.
    pub fn close(&mut self, id: TabId) -> bool {
        let Some(index) = self.items.iter().position(|tab| tab.id == id) else {
            return false;
        };
        let changed = id == self.active;
        let zoom = self.current().zoom;
        self.items.remove(index);
        if self.items.is_empty() {
            self.push(Document::default(), ScrollAnchor::TOP, zoom);
        } else if changed {
            self.active = self.items[index.min(self.items.len() - 1)].id;
        }
        changed
    }

    pub fn move_to(&mut self, id: TabId, target: TabId) {
        let Some(from) = self.items.iter().position(|tab| tab.id == id) else {
            return;
        };
        let Some(to) = self.items.iter().position(|tab| tab.id == target) else {
            return;
        };
        let tab = self.items.remove(from);
        self.items.insert(to, tab);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_files_keeps_the_previous_document_and_deduplicates() {
        let mut tabs = Tabs::new(Document::default(), 1.0);
        tabs.open(Path::new("one.md"), ScrollAnchor::TOP, 1.0);
        let first = tabs.active;
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        assert_eq!(tabs.items.len(), 2);
        tabs.open(Path::new("one.md"), ScrollAnchor::TOP, 1.0);
        assert_eq!(tabs.active, first);
        assert_eq!(tabs.items.len(), 2);
    }

    #[test]
    fn switching_preserves_scroll_zoom_and_link_history() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let first = tabs.active;
        let mut document = tabs.current().document.clone();
        document.navigate_to("linked.md");
        let anchor = ScrollAnchor {
            line: 42,
            fraction: 0.25,
        };
        tabs.store_active(document, anchor, 1.5);
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        tabs.select(first);
        assert_eq!(tabs.current().anchor, anchor);
        assert_eq!(tabs.current().zoom, 1.5);
        assert!(tabs.current().document.history.can_go_back());
        assert_eq!(tabs.current().document.file(), Some(Path::new("linked.md")));
    }

    #[test]
    fn reorder_and_background_close_do_not_change_active_identity() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let first = tabs.active;
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        let second = tabs.active;
        tabs.move_to(second, first);
        assert_eq!(tabs.items[0].id, second);
        assert_eq!(tabs.active, second);
        assert!(!tabs.close(first));
        assert_eq!(tabs.active, second);
        assert!(!tabs.close(999));
    }

    #[test]
    fn closing_active_selects_neighbor_and_last_returns_to_welcome() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let first = tabs.active;
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        let second = tabs.active;
        assert!(tabs.close(second));
        assert_eq!(tabs.active, first);
        assert!(tabs.close(first));
        assert!(tabs.current().document.file().is_none());
        assert_ne!(tabs.active, first);
    }

    #[test]
    fn welcome_never_replaces_a_document_and_is_reused() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        tabs.welcome(1.0);
        let welcome = tabs.active;
        tabs.welcome(1.0);
        assert_eq!(tabs.items.len(), 2);
        assert_eq!(tabs.active, welcome);
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        assert_eq!(tabs.items.len(), 2);
    }
}
