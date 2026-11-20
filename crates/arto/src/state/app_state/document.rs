//! The active document and its navigation history. Inactive documents are kept
//! by `crate::tabs`; the viewer continues to use one active projection.

mod access;
mod file_ops;
mod history;
mod model;

pub use model::{Document, DocumentContent, Unreadable};
