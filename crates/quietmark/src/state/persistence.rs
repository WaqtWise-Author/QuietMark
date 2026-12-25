use dioxus::desktop::tao::dpi::{LogicalPosition, LogicalSize};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::LazyLock;

use crate::state::AppState;
use crate::theme::Theme;
use crate::utils::data_store::{app_data_file, JsonFile};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

impl From<LogicalPosition<i32>> for Position {
    fn from(from: LogicalPosition<i32>) -> Self {
        Self {
            x: from.x,
            y: from.y,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl From<LogicalSize<u32>> for Size {
    fn from(from: LogicalSize<u32>) -> Self {
        Self {
            width: from.width,
            height: from.height,
        }
    }
}

/// Persisted state from the last closed window
///
/// This is a subset of AppState that gets saved to session.json
/// when a window closes and loaded on app startup.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PersistedState {
    /// The single root a window used to have.
    ///
    /// Kept so a state file written before roots became a list still restores
    /// something; [`PersistedState::temporary_roots`] folds it into `temps`.
    pub directory: Option<PathBuf>,
    /// The window's temporary roots, oldest first.
    ///
    /// Places are not here: they are the directory bookmarks, saved once and
    /// shared by every window rather than restored per window.
    #[serde(default)]
    pub temps: Vec<PathBuf>,
    pub theme: Theme,
    pub sidebar_pinned: bool,
    pub sidebar_width: f64,
    /// Whether `sidebar_width` was written by a version whose panel opens at
    /// today's width. A file without it is from before the panel was widened.
    #[serde(default)]
    pub sidebar_widened: bool,
    #[serde(default = "default_zoom_level")]
    pub sidebar_zoom_level: f64,
    #[serde(default = "default_zoom_level")]
    pub zoom_level: f64,
}

/// The width the panel opened at before its rows grew. A window that saved
/// exactly this back then never had its panel dragged, so it takes today's.
const EARLIER_SIDEBAR_WIDTH: f64 = 280.0;

fn default_zoom_level() -> f64 {
    1.0
}

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            directory: None,
            temps: Vec::new(),
            theme: Theme::Light,
            sidebar_pinned: false,
            sidebar_width: crate::config::DEFAULT_SIDEBAR_WIDTH,
            sidebar_widened: true,
            sidebar_zoom_level: 1.0,
            zoom_level: 1.0,
        }
    }
}

impl From<&AppState> for PersistedState {
    fn from(state: &AppState) -> Self {
        let sidebar = state.sidebar.read();
        Self {
            // The window's own folder and never a bookmark standing in for it,
            // which would come back as the folder the window is in.
            directory: sidebar.roots.temps().last().cloned(),
            temps: sidebar.roots.temps().to_vec(),
            theme: *state.current_theme.read(),
            sidebar_pinned: sidebar.pinned,
            sidebar_width: sidebar.width,
            sidebar_widened: true,
            sidebar_zoom_level: sidebar.zoom_level,
            zoom_level: *state.zoom_level.read(),
        }
    }
}

impl PersistedState {
    /// The temporary roots to restore, older files included.
    ///
    /// A state file from before this field existed carries a single
    /// `directory` instead; treating it as the one temporary root restores
    /// exactly what that window was showing.
    pub fn temporary_roots(&self) -> Vec<PathBuf> {
        if !self.temps.is_empty() {
            return self.temps.clone();
        }
        self.directory.iter().cloned().collect()
    }

    fn file() -> &'static JsonFile<Self> {
        static FILE: LazyLock<JsonFile<PersistedState>> =
            LazyLock::new(|| JsonFile::at(app_data_file("state.json")));
        &FILE
    }

    /// The state with the panel's width brought up to date.
    fn with_todays_panel(mut self) -> Self {
        if !self.sidebar_widened && self.sidebar_width == EARLIER_SIDEBAR_WIDTH {
            self.sidebar_width = crate::config::DEFAULT_SIDEBAR_WIDTH;
        }
        self
    }

    /// Load persisted state from file or return default
    pub fn load() -> Self {
        let mut state = Self::file().load_or_default().with_todays_panel();
        if state.theme == Theme::Auto {
            state.theme = crate::theme::fixed_theme(state.theme);
            state.save();
        }
        state
    }

    /// Save persisted state to file
    ///
    /// This function should be called when a window is closing to persist its state.
    pub fn save(&self) {
        let file = Self::file();

        tracing::debug!(
            path = %file.path().display(),
            theme = ?self.theme,
            sidebar_pinned = self.sidebar_pinned,
            sidebar_width = self.sidebar_width,
            sidebar_zoom_level = self.sidebar_zoom_level,
            zoom_level = self.zoom_level,
            "Saving persisted state"
        );

        if let Err(e) = file.save(self) {
            tracing::warn!(error = %e, "Failed to save persisted state");
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_state_file_from_before_roots_were_a_list_still_restores() {
        // Only `directory` was written then, so it is the one root to bring back.
        let json = r#"{"directory": "/w/quietmark"}"#;
        let state: PersistedState = serde_json::from_str(json).unwrap();

        assert_eq!(state.temporary_roots(), vec![PathBuf::from("/w/quietmark")]);
    }

    #[test]
    fn temps_win_over_the_single_directory_once_they_exist() {
        let state = PersistedState {
            directory: Some(PathBuf::from("/old")),
            temps: vec![PathBuf::from("/a"), PathBuf::from("/b")],
            ..Default::default()
        };

        assert_eq!(
            state.temporary_roots(),
            vec![PathBuf::from("/a"), PathBuf::from("/b")]
        );
    }

    #[test]
    fn no_roots_at_all_restores_nothing() {
        assert!(PersistedState::default().temporary_roots().is_empty());
    }

    use super::*;
    use indoc::indoc;

    #[test]
    fn test_default_sidebar_state() {
        let state = PersistedState::default();

        // The panel defaults to unpinned (peek mode)
        assert!(!state.sidebar_pinned);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let state = PersistedState {
            sidebar_pinned: false,
            ..Default::default()
        };

        let json = serde_json::to_string(&state).unwrap();
        let parsed: PersistedState = serde_json::from_str(&json).unwrap();

        assert!(!parsed.sidebar_pinned);
    }

    #[test]
    fn test_deserialize_missing_fields_uses_defaults() {
        // Simulates loading an old state.json that lacks sidebar pinned fields.
        // #[serde(default)] on the struct fills missing fields from PersistedState::default().
        let json = indoc! {r#"
            {
                "theme": "auto",
                "sidebarWidth": 300.0
            }
        "#};

        let parsed: PersistedState = serde_json::from_str(json).unwrap();

        assert!(!parsed.sidebar_pinned);
        assert_eq!(parsed.sidebar_width, 300.0);
    }

    #[test]
    fn test_deserialize_only_pinned() {
        let json = indoc! {r#"
            {
                "sidebarPinned": true
            }
        "#};

        let parsed: PersistedState = serde_json::from_str(json).unwrap();

        assert!(parsed.sidebar_pinned);
    }

    #[test]
    fn test_serialization_roundtrip_pinned_true() {
        let state = PersistedState {
            sidebar_pinned: true,
            ..Default::default()
        };

        let json = serde_json::to_string_pretty(&state).unwrap();
        let parsed: PersistedState = serde_json::from_str(&json).unwrap();

        assert!(parsed.sidebar_pinned);
    }

    #[test]
    fn a_width_from_before_the_wider_panel_takes_todays() {
        let widened = |json: &str| {
            let state: PersistedState = serde_json::from_str(json).unwrap();
            state.with_todays_panel().sidebar_width
        };

        assert_eq!(
            widened(r#"{"sidebarWidth": 280.0}"#),
            crate::config::DEFAULT_SIDEBAR_WIDTH
        );
        assert_eq!(widened(r#"{"sidebarWidth": 300.0}"#), 300.0);
    }

    #[test]
    fn a_panel_dragged_to_the_earlier_width_stays_there() {
        let state = PersistedState {
            sidebar_width: EARLIER_SIDEBAR_WIDTH,
            ..Default::default()
        };

        let json = serde_json::to_string(&state).unwrap();
        let parsed: PersistedState = serde_json::from_str(&json).unwrap();

        assert_eq!(
            parsed.with_todays_panel().sidebar_width,
            EARLIER_SIDEBAR_WIDTH
        );
    }

    #[test]
    fn test_deserialize_explicit_false_preserved() {
        // User unpinned the panel → sidebarPinned: false persisted.
        // `rightSidebarPinned`, `sidebarShowAllFiles` and `contentFullWidth`
        // are what a state.json written before those were removed still
        // carries; they are ignored, not an error.
        let json = indoc! {r#"
            {
                "sidebarPinned": false,
                "rightSidebarPinned": false,
                "sidebarShowAllFiles": true,
                "contentFullWidth": true
            }
        "#};

        let parsed: PersistedState = serde_json::from_str(json).unwrap();

        assert!(!parsed.sidebar_pinned);
    }
}
