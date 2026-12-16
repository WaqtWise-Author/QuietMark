//! Compatibility facade for Dioxus 0.7's `tao = 0.34.x` dependency range.
//!
//! The public API is re-exported from upstream `tao` 0.36.0, which includes
//! the Windows input-lock deadlock fix from tauri-apps/tao#1215. Features are
//! forwarded explicitly so the defaults stay aligned with `tao` 0.34.8.

pub use tao_upstream::*;
