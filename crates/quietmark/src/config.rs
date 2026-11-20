//! The live configuration of the running app.
//!
//! The types and the on-disk format live in `quietmark-config`; this module holds
//! the single loaded instance every window reads and the channel that tells
//! them when it changed.

pub use quietmark_config::*;

use crate::watcher::FILE_WATCHER;
use parking_lot::RwLock;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use tokio::sync::{broadcast, watch};

/// Global configuration instance.
///
/// A file that cannot be read keeps its defaults while the other file loads.
pub static CONFIG: LazyLock<RwLock<Config>> = LazyLock::new(|| {
    let mut config = Config::default_with_keybindings();
    reload_parts(&mut config);
    RwLock::new(config)
});

/// Latest autosave error, retained if the preferences window closes before it can display it.
pub static CONFIG_SAVE_ERROR: LazyLock<watch::Sender<Option<String>>> =
    LazyLock::new(|| watch::channel(None).0);

/// Broadcast channel to notify all windows when config changes.
/// Subscribers call `.subscribe()` to get a receiver.
pub static CONFIG_CHANGED_BROADCAST: LazyLock<broadcast::Sender<()>> =
    LazyLock::new(|| broadcast::channel(16).0);

/// Read `config.json` and `keys.toml` again whenever one of them changes on
/// disk, and tell every window when that changed the configuration.
///
/// Some settings can also be edited directly in configuration files, and
/// window and are only ever written by hand, so an edit made in another
/// program has to reach the running app as one made in the preferences
/// does. The files are watched where they really are, so a configuration
/// kept elsewhere and linked into place is still seen.
///
/// Their directories are watched rather than the files: an editor saving by
/// renaming a new file into place would leave a watch on the old one behind,
/// and on a first launch there is no file yet to watch.
pub fn watch_config_files() {
    let files: Vec<PathBuf> = [Config::path(), Config::keys_path(), Config::mappings_path()]
        .into_iter()
        .map(|path| std::fs::canonicalize(&path).unwrap_or(path))
        .collect();
    let directories: HashSet<PathBuf> = files
        .iter()
        .filter_map(|file| file.parent().map(Path::to_path_buf))
        .collect();

    for directory in directories {
        let files = files.clone();
        std::thread::spawn(move || {
            // On a first launch nothing has been saved yet, and a directory
            // that does not exist cannot be watched; made here, the files
            // the first save writes into it are seen like any later edit.
            if let Err(error) = std::fs::create_dir_all(&directory) {
                tracing::warn!(%error, ?directory, "config directory could not be made");
            }
            let mut changes = match FILE_WATCHER.watch_directory_non_recursive_blocking(&directory)
            {
                Ok(changes) => changes,
                Err(error) => {
                    tracing::warn!(%error, ?directory, "config directory is not watched");
                    return;
                }
            };
            // The app keeps its own files beside the configuration, and
            // writes them far more often than anyone edits it.
            while let Some(changed) = changes.blocking_recv() {
                if is_config_file_touched(&files, &changed) {
                    reload();
                }
            }
        });
    }
}

fn is_config_file_touched(files: &[PathBuf], changed: &[PathBuf]) -> bool {
    changed.iter().any(|path| files.contains(path))
}

fn reload() {
    let changed = {
        let mut current = CONFIG.write();
        let previous = current.clone();
        reload_parts(&mut current);
        *current != previous
    };
    if changed {
        tracing::info!("configuration reloaded from disk");
        CONFIG_CHANGED_BROADCAST.send(()).ok();
    }
}

fn reload_parts(config: &mut Config) {
    for error in config.reload_parts() {
        tracing::warn!(%error, "Keeping the preferences or shortcuts already in use for this file");
    }
    if config.theme.default_theme == Theme::Auto {
        let baseline = config.clone();
        let mut migrated = baseline.clone();
        migrated.theme.default_theme = crate::theme::fixed_theme(Theme::Auto);
        for error in migrated.save_changes(&baseline, config) {
            tracing::warn!(%error, "Could not persist the fixed theme migration");
            CONFIG_SAVE_ERROR.send_replace(Some(error.to_string()));
        }
        // Retain the fixed choice for this session even if disk is read-only.
        config.theme.default_theme = migrated.theme.default_theme;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_change_to_a_config_file_is_read_again() {
        let files = vec![
            PathBuf::from("/c/config.json"),
            PathBuf::from("/c/keys.toml"),
        ];

        assert!(is_config_file_touched(
            &files,
            &[
                PathBuf::from("/c/state.json"),
                PathBuf::from("/c/keys.toml")
            ]
        ));
        assert!(!is_config_file_touched(
            &files,
            &[PathBuf::from("/c/state.json"), PathBuf::from("/c")]
        ));
    }
}
