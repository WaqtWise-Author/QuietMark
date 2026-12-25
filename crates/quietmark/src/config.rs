//! The live configuration of the running app.
//!
//! The types and the on-disk format live in `quietmark-config`; this module holds
//! the single loaded instance every window reads and the channel that tells
//! them when it changed.

pub use quietmark_config::*;

use crate::watcher::FILE_WATCHER;
use parking_lot::RwLock;
use std::path::Path;
use std::sync::LazyLock;
use tokio::sync::{broadcast, watch};

/// Global configuration instance.
///
/// A file that cannot be read leaves every preference at its default.
pub static CONFIG: LazyLock<RwLock<Config>> = LazyLock::new(|| {
    let mut config = Config::default();
    reload_config(&mut config);
    RwLock::new(config)
});

/// Latest autosave error, retained if the preferences window closes before it can display it.
pub static CONFIG_SAVE_ERROR: LazyLock<watch::Sender<Option<String>>> =
    LazyLock::new(|| watch::channel(None).0);

/// Broadcast channel to notify all windows when config changes.
/// Subscribers call `.subscribe()` to get a receiver.
pub static CONFIG_CHANGED_BROADCAST: LazyLock<broadcast::Sender<()>> =
    LazyLock::new(|| broadcast::channel(16).0);

/// Read `config.json` again whenever it changes on disk, and tell every
/// window when that changed the configuration.
///
/// Settings can also be edited directly in the file, so an edit made in
/// another program has to reach the running app as one made in the
/// preferences does. The file is watched where it really is, so a
/// configuration kept elsewhere and linked into place is still seen.
///
/// Its directory is watched rather than the file: an editor saving by
/// renaming a new file into place would leave a watch on the old one behind,
/// and on a first launch there is no file yet to watch.
pub fn watch_config_file() {
    let path = Config::path();
    let file = std::fs::canonicalize(&path).unwrap_or(path);
    let Some(directory) = file.parent().map(Path::to_path_buf) else {
        return;
    };

    std::thread::spawn(move || {
        // On a first launch nothing has been saved yet, and a directory
        // that does not exist cannot be watched; made here, the file the
        // first save writes into it is seen like any later edit.
        if let Err(error) = std::fs::create_dir_all(&directory) {
            tracing::warn!(%error, ?directory, "config directory could not be made");
        }
        let mut changes = match FILE_WATCHER.watch_directory_non_recursive_blocking(&directory) {
            Ok(changes) => changes,
            Err(error) => {
                tracing::warn!(%error, ?directory, "config directory is not watched");
                return;
            }
        };
        // The app keeps its own files beside the configuration, and
        // writes them far more often than anyone edits it.
        while let Some(changed) = changes.blocking_recv() {
            if changed.contains(&file) {
                reload();
            }
        }
    });
}

fn reload() {
    let changed = {
        let mut current = CONFIG.write();
        let previous = current.clone();
        reload_config(&mut current);
        *current != previous
    };
    if changed {
        tracing::info!("configuration reloaded from disk");
        CONFIG_CHANGED_BROADCAST.send(()).ok();
    }
}

fn reload_config(config: &mut Config) {
    if let Err(error) = config.reload() {
        tracing::warn!(%error, "Keeping the preferences already in use");
    }
}
