use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod atomic_write;
mod color_theme;
mod font_stack;
mod full_screen_config;
mod persistence;
mod reading_config;
mod schema;
mod sidebar_config;
mod theme_config;
mod typography_config;
mod zoom_config;

pub use atomic_write::*;
pub use color_theme::*;
pub use full_screen_config::*;
pub use persistence::*;
pub use quietmark_keybindings::{BindingSet, KeyAction, Preset};
pub use quietmark_markdown::{RawHtml, RenderOptions};
pub use quietmark_types::{FileOpenBehavior, Theme};
pub use reading_config::*;
pub use schema::*;
pub use sidebar_config::*;
pub use theme_config::*;
pub use typography_config::*;
pub use zoom_config::*;

/// Global application configuration
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
#[schemars(title = "Quiet Mark configuration")]
pub struct Config {
    /// The JSON Schema editors validate this file against.
    #[serde(rename = "$schema")]
    pub schema: SchemaUrl,
    // Owned by the crate that renders (quietmark-markdown) so every consumer of
    // the pipeline shares one definition.
    /// How Markdown is rendered.
    pub markdown: RenderOptions,
    pub theme: ThemeConfig,
    pub sidebar: SidebarConfig,
    /// How the text and Markdown heading decoration of a document are presented.
    pub typography: TypographyConfig,
    /// How the reading of a document is measured and shown, and what is
    /// marked on it.
    pub reading: ReadingConfig,
    /// Keybindings live in their own file (`keys.toml`), so they are
    /// neither read from nor written to `config.json`.
    #[serde(skip_serializing, skip_deserializing, default)]
    pub keybindings: BindingSet,
    /// The preset `keys.toml` starts from; the file holds how
    /// `keybindings` differ from it.
    #[serde(skip_serializing, skip_deserializing, default)]
    pub keybinding_preset: Preset,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_advanced_preferences_do_not_change_reader_settings() {
        let expected = Config::default();
        let mut old = serde_json::to_value(&expected).unwrap();
        old["lenses"] = serde_json::json!([{"id":"old-agent","command":["unused"]}]);
        old["reading"]["showChanges"] = true.into();
        old["reading"]["ignoreWhitespaceChanges"] = false.into();
        let current: Config = serde_json::from_value(old).unwrap();
        assert_eq!(current, expected);
        let saved = serde_json::to_value(current).unwrap();
        assert!(saved.get("lenses").is_none());
        assert!(saved["reading"].get("showChanges").is_none());
        assert!(saved["reading"].get("ignoreWhitespaceChanges").is_none());
    }

    fn assert_keybindings_empty(set: &BindingSet) {
        assert!(set.global.is_empty());
        assert!(set.content.is_empty());
        assert!(set.sidebar.is_empty());
        assert!(set.search.is_empty());
    }

    #[test]
    fn obsolete_language_settings_are_ignored_and_not_saved() {
        let config: Config = serde_json::from_value(serde_json::json!({
            "language": "ja",
            "typography": {"cjkFontLanguage": "ja"},
            "reading": {"charactersPerMinute": 500},
            "markdown": {"cjkEmphasis": true}
        }))
        .unwrap();
        let json = serde_json::to_value(config).unwrap();
        assert!(json.get("language").is_none());
        assert!(json["typography"].get("cjkFontLanguage").is_none());
        assert!(json["reading"].get("charactersPerMinute").is_none());
        assert!(json["markdown"].get("cjkEmphasis").is_none());
    }

    #[test]
    fn test_config_default() {
        let config = Config::default();

        // The page is painted with Beam until something else is chosen.
        assert_eq!(config.theme.light_theme, ColorTheme::LightBeam);
        assert_eq!(config.theme.dark_theme, ColorTheme::DarkBeam);

        // Markdown defaults: the constructs QuietMark reads are on, and the two
        // choices that change what a GitHub-rendered document looks like are
        // where GitHub leaves them.
        assert!(config.markdown.auto_link_urls);
        assert!(config.markdown.math);
        assert!(config.markdown.wiki_links);
        assert!(!config.markdown.heading_permalinks);
        assert_eq!(config.markdown.raw_html, RawHtml::Filter);

        // Sidebar defaults
        assert_eq!(config.sidebar.min_content_width, 640.0);
        assert_eq!(config.sidebar.recent_trace, RecentTrace::HiddenWhenSidebar);
        assert_eq!(config.sidebar.recent_trace_count, 6);

        // Typography defaults: the page as it was before it could be set
        assert_eq!(config.typography, TypographyConfig::default());
        assert_eq!(config.typography.measure, 60.0);
        assert_eq!(config.typography.font_family, FontFamilyChoice::Sans);
        assert!(config.typography.show_heading_borders);
        // Reading defaults
        assert!(config.reading.show_time);
        assert_eq!(config.reading.words_per_minute, 230);
        assert_eq!(config.reading.min_minutes, 3);

        // Keybindings defaults
        assert_keybindings_empty(&config.keybindings);
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let config = Config {
            schema: SchemaUrl("https://example.com/config.schema.json".to_string()),
            theme: ThemeConfig {
                light_theme: ColorTheme::LightHighContrast,
                dark_theme: ColorTheme::DarkBalancedContrast,
                icon_size: 50.0,
            },
            markdown: RenderOptions {
                auto_link_urls: true,
                ..Default::default()
            },
            sidebar: SidebarConfig {
                min_content_width: 800.0,
                recent_trace: RecentTrace::Always,
                recent_trace_count: 4,
                on_open: OpenFromPanel::ClosePanel,
                peek_on_hover: false,
                pin_on: PinPanelOn::DoubleClick,
            },
            typography: TypographyConfig {
                measure: 45.0,
                line_height: 1.8,
                font_family: FontFamilyChoice::Serif,
                custom_font_family: String::new(),
                font_size: 18.0,
                show_heading_borders: false,
            },
            reading: ReadingConfig {
                show_time: false,
                ..Default::default()
            },
            keybindings: BindingSet {
                global: vec![KeyAction {
                    key: "Ctrl+k".to_string(),
                    action: "file.open".to_string(),
                }],
                ..Default::default()
            },
            keybinding_preset: Preset::Vim,
        };

        let json = serde_json::to_string_pretty(&config).unwrap();
        let parsed: Config = serde_json::from_str(&json).unwrap();
        assert!(!json.contains("\"keybindings\""));
        assert!(!json.contains("\"keybindingPreset\""));

        assert_eq!(parsed.theme, config.theme);
        assert_eq!(parsed.sidebar, config.sidebar);
        assert_eq!(parsed.typography, config.typography);
        assert_eq!(parsed.reading, config.reading);
        assert_keybindings_empty(&parsed.keybindings);
    }

    #[test]
    fn an_empty_config_uses_defaults() {
        let parsed: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(parsed, Config::default());
    }

    /// A configuration as the last version wrote it: a Startup page, defaults
    /// for a new window and a palette that is no longer offered. All of that
    /// goes, and nothing else does.
    #[test]
    fn settings_no_longer_offered_are_ignored_and_the_rest_is_kept() {
        let config: Config = serde_json::from_value(serde_json::json!({
            "fileOpen": "new_window", "windowSize": {"onStartup": "last_closed"},
            "windowPosition": {"positionOffset": {"x": 20, "y": 20}},
            "directory": {"defaultDirectory": "/old", "onStartup": "default"},
            "theme": {
                "defaultTheme": "auto", "lightTheme": "light_solarized",
                "darkTheme": "dark_high_contrast", "iconSize": 25.0,
                "onStartup": "default", "onNewWindow": "default"
            },
            "sidebar": {
                "defaultPinned": true, "defaultWidth": 320.0,
                "defaultShowAllFiles": true, "defaultZoomLevel": 1.2,
                "minContentWidth": 700.0, "peekOnHover": false,
                "onStartup": "default", "onNewWindow": "default"
            },
            "zoom": {"defaultZoomLevel": 1.5, "onStartup": "default", "onNewWindow": "default"},
            "typography": {"fontSize": 19.0}
        }))
        .unwrap();
        assert_eq!(
            config,
            Config {
                theme: ThemeConfig {
                    light_theme: ColorTheme::Light,
                    dark_theme: ColorTheme::DarkHighContrast,
                    icon_size: 25.0,
                },
                sidebar: SidebarConfig {
                    min_content_width: 700.0,
                    peek_on_hover: false,
                    ..Default::default()
                },
                typography: TypographyConfig {
                    font_size: 19.0,
                    ..Default::default()
                },
                ..Default::default()
            }
        );
        let saved = serde_json::to_value(config).unwrap();
        for key in [
            "fileOpen",
            "windowSize",
            "windowPosition",
            "directory",
            "zoom",
        ] {
            assert!(saved.get(key).is_none(), "{key}");
        }
        for section in ["theme", "sidebar"] {
            for key in saved[section].as_object().unwrap().keys() {
                assert!(!key.starts_with("default"), "{section}.{key}");
                assert!(!["onStartup", "onNewWindow"].contains(&key.as_str()));
            }
        }
    }

    #[test]
    fn empty_preference_sections_use_their_defaults() {
        let config: Config = serde_json::from_value(serde_json::json!({
            "theme": {}, "sidebar": {},
            "markdown": {}, "typography": {}, "reading": {"fullScreen": {}}
        }))
        .unwrap();
        assert_eq!(config, Config::default());
    }

    #[test]
    fn partial_preference_defaults_do_not_accept_invalid_explicit_values() {
        for invalid in [
            serde_json::json!({"sidebar": {"minContentWidth": "large"}}),
            serde_json::json!({"theme": {"lightTheme": "invalid"}}),
            serde_json::json!({"sidebar": {"peekOnHover": "yes"}}),
        ] {
            assert!(serde_json::from_value::<Config>(invalid).is_err());
        }
    }
}
