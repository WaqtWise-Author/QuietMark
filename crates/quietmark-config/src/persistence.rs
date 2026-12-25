//! Where the configuration files live and how they are read and written.
//!
//! Preferences are `config.json` in the platform configuration directory under
//! `quietmark/`, falling back to `~/.quietmark/` when the platform directory is
//! unknown.

use crate::{write_atomically, Access, Config};
use std::fs;
use std::path::{Path, PathBuf};

const CONFIG_FILENAME: &str = "config.json";

/// Why the configuration could not be loaded or saved.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("cannot write {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot serialize configuration: {0}")]
    Serialize(#[source] serde_json::Error),
}

impl ConfigError {
    /// Whether the file simply does not exist.
    ///
    /// Loaders fall back to defaults only in this case; a file that exists
    /// but cannot be read (permissions, a directory in its place) is an
    /// error the caller must see.
    pub fn is_not_found(&self) -> bool {
        matches!(
            self,
            ConfigError::Read { source, .. } if source.kind() == std::io::ErrorKind::NotFound
        )
    }
}

impl Config {
    /// Get the configuration file path based on the platform
    pub fn path() -> PathBuf {
        config_file(CONFIG_FILENAME)
    }

    /// Load `config.json` from a specific file, which must exist.
    pub fn load_preferences_from(config_path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let config_path = config_path.as_ref();
        let config = read_json(config_path)?;
        tracing::debug!(config_path = %config_path.display(), "Configuration loaded");
        Ok(config)
    }

    /// Read the file again, keeping the last good values if it cannot be read.
    /// Without a file every preference is at its default.
    pub fn reload(&mut self) -> Result<(), ConfigError> {
        self.reload_from(&Self::path())
    }

    fn reload_from(&mut self, config: &Path) -> Result<(), ConfigError> {
        // Try the read rather than testing existence first: `Path::exists`
        // answers false for a permission error too, which would silently
        // turn an unreadable config.json into the defaults.
        *self = match Self::load_preferences_from(config) {
            Err(error) if error.is_not_found() => Self::default(),
            result => result?,
        };
        Ok(())
    }

    /// Save the draft if it was edited since it was opened, and update the
    /// live settings once it is written.
    pub fn save_changes(&self, baseline: &Self, current: &mut Self) -> Result<(), ConfigError> {
        self.save_changes_to(baseline, current, &Self::path())
    }

    fn save_changes_to(
        &self,
        baseline: &Self,
        current: &mut Self,
        config: &Path,
    ) -> Result<(), ConfigError> {
        if self != baseline {
            save_preferences(config, self)?;
            current.clone_from(self);
        }
        Ok(())
    }
}

/// `<platform config dir>/quietmark/<name>`, or `~/.quietmark/<name>` when the platform
/// has no configuration directory, or just `<name>` as a last resort.
fn config_file(name: &str) -> PathBuf {
    if let Some(mut path) = dirs::config_dir() {
        path.push("quietmark");
        path.push(name);
        return path;
    }
    if let Some(mut path) = dirs::home_dir() {
        path.push(".quietmark");
        path.push(name);
        return path;
    }
    PathBuf::from(name)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, ConfigError> {
    let content = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    serde_json::from_str(&content).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })
}

fn save_preferences(path: &Path, config: &Config) -> Result<(), ConfigError> {
    // Leave an existing malformed file in place so a hand edit can be corrected.
    match read_json::<Config>(path) {
        Ok(_) => {}
        Err(error) if error.is_not_found() => {}
        Err(error) => return Err(error),
    }
    write_json(path, config)
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), ConfigError> {
    let content = serde_json::to_string_pretty(value).map_err(ConfigError::Serialize)?;
    write_atomically(path, content.as_bytes(), Access::Kept).map_err(|source| ConfigError::Write {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_missing_file_counts_as_not_found() {
        let dir = tempfile::tempdir().unwrap();

        let missing = read_json::<Config>(&dir.path().join("missing.json")).unwrap_err();
        assert!(missing.is_not_found());

        let malformed_path = dir.path().join("config.json");
        fs::write(&malformed_path, "{ not json").unwrap();
        let malformed = read_json::<Config>(&malformed_path).unwrap_err();
        assert!(!malformed.is_not_found());

        // A directory where the file should be exists but cannot be read.
        let in_the_way = read_json::<Config>(dir.path()).unwrap_err();
        assert!(!in_the_way.is_not_found());
    }

    #[test]
    fn read_json_reports_the_offending_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        fs::write(&path, "{ not json").unwrap();

        let err = read_json::<Config>(&path).unwrap_err();
        assert!(matches!(err, ConfigError::Parse { .. }));
        assert!(err.to_string().contains("config.json"));
    }

    #[test]
    fn load_preferences_from_reads_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.json");
        fs::write(
            &config_path,
            r#"{"theme":{"darkTheme":"dark_high_contrast"}}"#,
        )
        .unwrap();

        let config = Config::load_preferences_from(&config_path).unwrap();
        assert_eq!(config.theme.dark_theme, crate::ColorTheme::DarkHighContrast);
    }

    #[test]
    fn load_preferences_from_requires_the_file_to_exist() {
        let dir = tempfile::tempdir().unwrap();
        let err = Config::load_preferences_from(dir.path().join("missing.json")).unwrap_err();
        assert!(matches!(err, ConfigError::Read { .. }));
    }

    /// Shortcuts used to be kept in `keys.toml`, and in `mappings.json` before
    /// that. A reader who has either keeps the file and loses nothing by it.
    #[test]
    fn shortcut_files_from_an_older_version_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.json");
        fs::write(&config_path, r#"{"typography":{"fontSize":20.0}}"#).unwrap();
        let old = [
            ("keys.toml", "preset = \"vim\""),
            ("mappings.json", "{ not json"),
        ];
        for (name, content) in old {
            fs::write(dir.path().join(name), content).unwrap();
        }

        let mut current = Config::default();
        current.reload_from(&config_path).unwrap();
        assert_eq!(current.typography.font_size, 20.0);

        let baseline = current.clone();
        let mut edited = baseline.clone();
        edited.typography.font_size = 18.0;
        edited
            .save_changes_to(&baseline, &mut current, &config_path)
            .unwrap();
        assert_eq!(current, edited);
        for (name, content) in old {
            assert_eq!(fs::read_to_string(dir.path().join(name)).unwrap(), content);
        }
    }

    #[test]
    fn a_missing_file_is_every_preference_at_its_default() {
        let dir = tempfile::tempdir().unwrap();
        let mut current = Config::default();
        current.typography.font_size = 20.0;
        current
            .reload_from(&dir.path().join("config.json"))
            .unwrap();
        assert_eq!(current, Config::default());
    }

    #[test]
    fn malformed_preferences_are_preserved_and_the_live_settings_kept() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("config.json");
        fs::write(&config_path, "{").unwrap();

        let mut live = Config::default();
        live.typography.font_size = 20.0;
        let baseline = live.clone();
        assert!(live.reload_from(&config_path).is_err());
        assert_eq!(live, baseline);

        let mut edited = baseline.clone();
        edited.typography.font_size = 18.0;
        assert!(edited
            .save_changes_to(&baseline, &mut live, &config_path)
            .is_err());
        assert_eq!(live, baseline);
        assert_eq!(fs::read_to_string(&config_path).unwrap(), "{");
    }

    #[test]
    fn write_json_creates_parent_directories() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");

        write_json(&path, &Config::default()).unwrap();
        let back: Config = read_json(&path).unwrap();
        assert_eq!(back, Config::default());
    }
}
