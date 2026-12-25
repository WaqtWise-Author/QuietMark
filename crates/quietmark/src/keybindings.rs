//! The app's side of the keyboard shortcuts.
//!
//! The table of keys and actions lives in `quietmark-keybindings`; the
//! dispatcher here turns an action into behavior.

pub mod dispatcher;

pub use quietmark_keybindings::*;
