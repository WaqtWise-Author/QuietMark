//! Reading and updating the document a window is showing.
//!
//! # Testing note
//!
//! These methods read and write Dioxus `Signal`s, which panic outside a
//! running Dioxus runtime, so they are exercised through the app rather than
//! by unit tests. What can be tested without one lives on [`Document`]
//! itself, in the parent module.

use super::{Document, DocumentContent};
use crate::state::AppState;
use dioxus::prelude::*;
use std::path::PathBuf;

impl AppState {
    /// The document on screen, as a clone.
    pub fn document(&self) -> Document {
        self.document.read().clone()
    }

    /// The file on screen, if what is shown came from one.
    pub fn current_file(&self) -> Option<PathBuf> {
        self.document.read().file().map(|file| file.to_path_buf())
    }

    /// Change the document in place.
    pub fn update_document<F>(&mut self, update_fn: F)
    where
        F: FnOnce(&mut Document),
    {
        update_fn(&mut self.document.write());
    }

    /// Read the document again from disk.
    ///
    /// Nothing about the document changes here; the viewer watches the
    /// counter and re-reads the file when it moves. It comes back at the
    /// place on screen, unless it is already on its way to another. One that
    /// could not be read is tried again.
    pub fn reload_document(&mut self) {
        if self.pending_scroll_anchor.peek().is_none() && self.current_file().is_some() {
            let here = *self.current_scroll_anchor.peek();
            self.pending_scroll_anchor.set(Some(here));
        }
        let current = *self.reload_trigger.read();
        self.reload_trigger.set(current + 1);
        let unread = match &self.document.peek().content {
            DocumentContent::FileError(file, _) => Some(file.clone()),
            _ => None,
        };
        if let Some(file) = unread {
            self.update_document(|document| document.content = DocumentContent::File(file));
        }
    }
}
