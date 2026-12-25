//! QuietMark's keyboard shortcuts.
//!
//! The set is short and fixed: there is nothing to configure, so all there is
//! here is the table of keys, the actions they run, and how a key is written
//! beside a menu item. The desktop app supplies the rest: hearing the keys,
//! and doing what an action asks for.

mod action;
mod shortcuts;

pub use action::*;
pub use shortcuts::*;

pub use keyboard_types::Modifiers;
