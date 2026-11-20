//! Immutable source snapshot for the rendered document.
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

/// A number no earlier call returned, across windows.
fn next_serial() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The source a document was rendered from, as it was when it was rendered:
/// the ranges on the page point into this text, not into whatever the file
/// holds by the time it is copied or highlighted.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderedSource {
    pub path: PathBuf,
    pub source: Arc<str>,
    /// Distinct for every render, so a delayed operation can tell whether the page it
    /// was meant for is still the one on screen.
    pub generation: u64,
}

impl RenderedSource {
    pub fn new(path: PathBuf, source: impl Into<Arc<str>>) -> Self {
        Self {
            path,
            source: source.into(),
            generation: next_serial(),
        }
    }
}
