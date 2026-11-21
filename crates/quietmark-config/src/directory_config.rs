use super::behavior::StartupBehavior;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Where the file tree is rooted when the app starts.
///
/// There is no `onNewWindow` here: which folders a new window starts with is
/// decided by the command that opened it — Cmd+N carries the places alone,
/// Cmd+Shift+N duplicates this window's temporary roots as well — rather
/// than by a setting that has to guess between them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct DirectoryConfig {
    /// Behavior on app startup: "default" or "last_closed"
    pub on_startup: StartupBehavior,
}
