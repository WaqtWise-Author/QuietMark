//! Window-local document tabs. IDs survive reordering; each tab owns its history.

use crate::scroll_anchor::ScrollAnchor;
use crate::state::Document;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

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

    /// Stable duplicate labels in creation order, independent of tab reordering.
    pub fn copy_numbers(&self, active_document: &Document) -> HashMap<TabId, (usize, usize)> {
        let mut by_file: HashMap<PathBuf, Vec<TabId>> = HashMap::new();
        for tab in &self.items {
            let document = if tab.id == self.active {
                active_document
            } else {
                &tab.document
            };
            if let Some(path) = document.file() {
                by_file.entry(path.to_path_buf()).or_default().push(tab.id);
            }
        }
        let mut labels = HashMap::new();
        for mut ids in by_file.into_values() {
            if ids.len() < 2 {
                continue;
            }
            ids.sort_unstable();
            let count = ids.len();
            for (index, id) in ids.into_iter().enumerate() {
                labels.insert(id, (count, index + 1));
            }
        }
        labels
    }

    /// Keyboard traversal ignores tabs being transferred to another window.
    pub fn keyboard_target(
        &self,
        from: TabId,
        pending: &[TabId],
        direction: isize,
        edge: bool,
    ) -> Option<TabId> {
        let ids: Vec<_> = self
            .items
            .iter()
            .map(|tab| tab.id)
            .filter(|id| !pending.contains(id))
            .collect();
        if edge {
            return if direction < 0 {
                ids.first().copied()
            } else {
                ids.last().copied()
            };
        }
        if ids.is_empty() {
            return None;
        }
        if let Some(index) = ids.iter().position(|id| *id == from) {
            let next = (index as isize + direction).rem_euclid(ids.len() as isize) as usize;
            return Some(ids[next]);
        }
        let index = self.items.iter().position(|tab| tab.id == from)?;
        if direction == 0 {
            return None;
        }
        let len = self.items.len() as isize;
        (1..=len)
            .map(|step| {
                let next = (index as isize + step * direction.signum()).rem_euclid(len) as usize;
                self.items[next].id
            })
            .find(|id| !pending.contains(id))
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
        if self.current().document.file() == Some(file) {
            return false;
        }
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

    /// Explicit duplication is the only open action that bypasses path deduplication.
    /// The copy owns a new ID and an independent snapshot of the source view.
    pub fn duplicate(&mut self, source: TabId) -> Option<TabId> {
        let index = self.items.iter().position(|tab| tab.id == source)?;
        let mut tab = self.items[index].clone();
        tab.document.file()?;
        tab.id = self.next_id;
        self.next_id += 1;
        let id = tab.id;
        self.items.insert(index + 1, tab);
        self.active = id;
        Some(id)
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
    fn duplicate_uses_a_new_id_and_independent_view_state() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let source = tabs.active;
        let first_anchor = ScrollAnchor {
            line: 42,
            fraction: 0.25,
        };
        let second_anchor = ScrollAnchor {
            line: 812,
            fraction: 0.5,
        };
        tabs.store_active(tabs.current().document.clone(), first_anchor, 1.2);
        let copy = tabs.duplicate(source).unwrap();
        assert_ne!(source, copy);
        assert_eq!(tabs.items[1].id, copy);
        assert_eq!(tabs.current().anchor, first_anchor);
        assert_eq!(tabs.current().zoom, 1.2);
        assert!(!tabs.open(Path::new("one.md"), ScrollAnchor::TOP, 1.0));
        tabs.store_active(tabs.current().document.clone(), second_anchor, 1.7);
        tabs.select(source);
        assert_eq!(tabs.current().anchor, first_anchor);
        assert_eq!(tabs.current().zoom, 1.2);
        assert_eq!(tabs.current().document.file(), Some(Path::new("one.md")));
        assert!(!tabs.current().document.history.can_go_back());
        tabs.select(copy);
        assert_eq!(tabs.current().anchor, second_anchor);
        assert_eq!(tabs.current().zoom, 1.7);
        assert_eq!(tabs.current().document.file(), Some(Path::new("one.md")));
        let mut document = tabs.current().document.clone();
        document.navigate_to("linked.md");
        tabs.store_active(document, second_anchor, 1.7);
        assert!(tabs.current().document.history.can_go_back());
        assert!(tabs.close(copy));
        assert_eq!(tabs.current().id, source);
    }

    #[test]
    fn duplicates_of_background_tabs_are_adjacent_and_welcome_is_not_duplicated() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let source = tabs.active;
        tabs.open(Path::new("two.md"), ScrollAnchor::TOP, 1.0);
        let other = tabs.active;
        let copy = tabs.duplicate(source).unwrap();
        assert_eq!(
            tabs.items.iter().map(|tab| tab.id).collect::<Vec<_>>(),
            vec![source, copy, other]
        );
        assert_eq!(tabs.current().document.file(), Some(Path::new("one.md")));
        tabs.welcome(1.0);
        let welcome = tabs.active;
        assert_eq!(tabs.duplicate(welcome), None);
        assert_eq!(tabs.duplicate(999), None);
        assert_eq!(tabs.active, welcome);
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

    #[test]
    fn keyboard_skips_transferring_tabs_and_copy_numbers_survive_reorder() {
        let mut tabs = Tabs::new(Document::new("one.md"), 1.0);
        let first = tabs.active;
        let copy = tabs.duplicate(first).unwrap();
        let third = tabs.duplicate(first).unwrap();
        tabs.move_to(first, copy);
        let labels = tabs.copy_numbers(&tabs.current().document);
        assert_eq!(labels[&first], (3, 1));
        assert_eq!(labels[&copy], (3, 2));
        assert_eq!(labels[&third], (3, 3));
        assert_eq!(tabs.keyboard_target(first, &[third], 1, false), Some(copy));
        assert_eq!(tabs.keyboard_target(first, &[third], -1, false), Some(copy));
        assert_eq!(
            tabs.keyboard_target(first, &[first, copy, third], 1, true),
            None
        );
        assert_eq!(tabs.keyboard_target(first, &[first], 1, false), Some(third));
    }
}
