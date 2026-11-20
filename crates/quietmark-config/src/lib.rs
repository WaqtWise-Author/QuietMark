use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod atomic_write;
mod behavior;
mod color_theme;
mod directory_config;
mod font_stack;
mod full_screen_config;
mod persistence;
mod reading_config;
mod schema;
mod sidebar_config;
mod theme_config;
mod typography_config;
mod window_dimension;
mod window_position_config;
mod window_size_config;
mod zoom_config;

pub use quietmark_keybindings::{BindingSet, KeyAction, Preset};
pub use quietmark_markdown::{RawHtml, RenderOptions};
pub use quietmark_types::{FileOpenBehavior, Theme};
pub use atomic_write::*;
pub use behavior::*;
pub use color_theme::*;
pub use directory_config::*;
pub use full_screen_config::*;
pub use persistence::*;
pub use reading_config::*;
pub use schema::*;
pub use sidebar_config::*;
pub use theme_config::*;
pub use typography_config::*;
pub use window_dimension::*;
pub use window_position_config::*;
pub use window_size_config::*;
pub use zoom_config::*;

/// Global application configuration
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
#[schemars(title = "Quiet Mark configuration")]
pub struct Config {
    /// The JSON Schema editors validate this file against.
    #[serde(rename = "$schema")]
    pub schema: SchemaUrl,
    pub directory: DirectoryConfig,
    pub file_open: FileOpenBehavior,
    // Owned by the crate that renders (quietmark-markdown) so every consumer of
    // the pipeline shares one definition.
    /// How Markdown is rendered.
    pub markdown: RenderOptions,
    pub theme: ThemeConfig,
    pub sidebar: SidebarConfig,
    pub window_position: WindowPositionConfig,
    pub window_size: WindowSizeConfig,
    pub zoom: ZoomConfig,
    /// How the text of a document is set.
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
    use std::path::PathBuf;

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

        // Theme defaults
        assert_eq!(config.theme.default_theme, Theme::Light);
        assert_eq!(config.theme.on_startup, StartupBehavior::Default);
        assert_eq!(config.theme.on_new_window, NewWindowBehavior::Default);
        assert_eq!(config.file_open, FileOpenBehavior::LastFocused);

        // Directory defaults
        assert_eq!(config.directory.default_directory, None);
        assert_eq!(config.directory.on_startup, StartupBehavior::Default);

        // Markdown defaults: the constructs QuietMark reads are on, and the two
        // choices that change what a GitHub-rendered document looks like are
        // where GitHub leaves them.
        assert!(config.markdown.auto_link_urls);
        assert!(config.markdown.math);
        assert!(config.markdown.wiki_links);
        assert!(!config.markdown.heading_permalinks);
        assert_eq!(config.markdown.raw_html, RawHtml::Filter);

        // Sidebar defaults
        assert!(!config.sidebar.default_pinned); // Default is false (unpinned, overlay on hover)
        assert_eq!(config.sidebar.min_content_width, 640.0);
        assert_eq!(config.sidebar.recent_trace, RecentTrace::HiddenWhenSidebar);
        assert_eq!(config.sidebar.recent_trace_count, 6);
        assert_eq!(config.sidebar.default_width, 280.0);
        assert!(!config.sidebar.default_show_all_files);
        assert_eq!(config.sidebar.default_zoom_level, 1.0);
        assert_eq!(config.sidebar.on_startup, StartupBehavior::Default);
        assert_eq!(config.sidebar.on_new_window, NewWindowBehavior::Default);

        // Window size defaults
        assert_eq!(config.window_size.default_size.width.value, 1000.0);
        assert_eq!(
            config.window_size.default_size.width.unit,
            WindowDimensionUnit::Pixels
        );
        assert_eq!(config.window_size.default_size.height.value, 800.0);
        assert_eq!(
            config.window_size.default_size.height.unit,
            WindowDimensionUnit::Pixels
        );
        assert_eq!(config.window_size.on_startup, StartupBehavior::Default);
        assert_eq!(config.window_size.on_new_window, NewWindowBehavior::Default);

        // Zoom defaults
        assert_eq!(config.zoom.default_zoom_level, 1.0);
        assert_eq!(config.zoom.on_startup, StartupBehavior::Default);
        assert_eq!(config.zoom.on_new_window, NewWindowBehavior::Default);

        // Typography defaults: the page as it was before it could be set
        assert_eq!(config.typography, TypographyConfig::default());
        assert_eq!(config.typography.measure, 60.0);
        assert_eq!(config.typography.font_family, FontFamilyChoice::Sans);
        // Reading defaults
        assert!(config.reading.show_time);
        assert_eq!(config.reading.words_per_minute, 230);
        assert_eq!(config.reading.min_minutes, 3);

        // Keybindings defaults
        assert_keybindings_empty(&config.keybindings);

        // Window position defaults
        assert_eq!(
            config.window_position.default_position_mode,
            WindowPositionMode::Coordinates
        );
        assert_eq!(config.window_position.position_offset.x, 20);
        assert_eq!(config.window_position.position_offset.y, 20);
        assert_eq!(config.window_position.default_position.x.value, 50.0);
        assert_eq!(
            config.window_position.default_position.x.unit,
            WindowDimensionUnit::Percent
        );
        assert_eq!(config.window_position.default_position.y.value, 50.0);
        assert_eq!(
            config.window_position.default_position.y.unit,
            WindowDimensionUnit::Percent
        );
        assert_eq!(config.window_position.on_startup, StartupBehavior::Default);
        assert_eq!(
            config.window_position.on_new_window,
            NewWindowBehavior::Default
        );
    }

    #[test]
    fn test_config_serialization_roundtrip() {
        let config = Config {
            schema: SchemaUrl("https://example.com/config.schema.json".to_string()),
            theme: ThemeConfig {
                default_theme: Theme::Dark,
                light_theme: ColorTheme::LightHighContrast,
                dark_theme: ColorTheme::DarkDimmed,
                icon_size: 50.0,
                on_startup: StartupBehavior::LastClosed,
                on_new_window: NewWindowBehavior::LastFocused,
            },
            file_open: FileOpenBehavior::CurrentScreen,
            markdown: RenderOptions {
                auto_link_urls: true,
                ..Default::default()
            },
            directory: DirectoryConfig {
                default_directory: Some(PathBuf::from("/home/user")),
                on_startup: StartupBehavior::Default,
            },
            sidebar: SidebarConfig {
                default_pinned: false,
                default_width: 320.0,
                default_show_all_files: true,
                default_zoom_level: 1.2,
                min_content_width: 800.0,
                recent_trace: RecentTrace::Always,
                recent_trace_count: 4,
                on_open: OpenFromPanel::ClosePanel,
                peek_on_hover: false,
                pin_on: PinPanelOn::DoubleClick,
                on_startup: StartupBehavior::LastClosed,
                on_new_window: NewWindowBehavior::LastFocused,
            },
            window_position: WindowPositionConfig {
                default_position: WindowPosition {
                    x: WindowDimension {
                        value: 10.0,
                        unit: WindowDimensionUnit::Percent,
                    },
                    y: WindowDimension {
                        value: 15.0,
                        unit: WindowDimensionUnit::Percent,
                    },
                },
                default_position_mode: WindowPositionMode::Mouse,
                position_offset: WindowPositionOffset { x: 24, y: 12 },
                on_startup: StartupBehavior::LastClosed,
                on_new_window: NewWindowBehavior::LastFocused,
            },
            window_size: WindowSizeConfig {
                default_size: WindowSize {
                    width: WindowDimension {
                        value: 1200.0,
                        unit: WindowDimensionUnit::Pixels,
                    },
                    height: WindowDimension {
                        value: 85.0,
                        unit: WindowDimensionUnit::Percent,
                    },
                },
                on_startup: StartupBehavior::LastClosed,
                on_new_window: NewWindowBehavior::LastFocused,
            },
            zoom: ZoomConfig {
                default_zoom_level: 1.5,
                on_startup: StartupBehavior::LastClosed,
                on_new_window: NewWindowBehavior::LastFocused,
            },
            typography: TypographyConfig {
                measure: 45.0,
                line_height: 1.8,
                font_family: FontFamilyChoice::Serif,
                custom_font_family: String::new(),
                font_size: 18.0,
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

        assert_eq!(parsed.theme.default_theme, Theme::Dark);
        assert_eq!(parsed.theme.light_theme, ColorTheme::LightHighContrast);
        assert_eq!(parsed.theme.dark_theme, ColorTheme::DarkDimmed);
        assert_eq!(parsed.theme.on_startup, StartupBehavior::LastClosed);
        assert_eq!(parsed.file_open, FileOpenBehavior::CurrentScreen);
        assert_eq!(
            parsed.directory.default_directory,
            Some(PathBuf::from("/home/user"))
        );
        assert!(!parsed.sidebar.default_pinned);
        assert_eq!(parsed.sidebar.default_width, 320.0);
        assert_eq!(parsed.sidebar.default_zoom_level, 1.2);
        assert_eq!(parsed.sidebar.min_content_width, 800.0);
        assert_eq!(parsed.sidebar.recent_trace, RecentTrace::Always);
        assert_eq!(parsed.sidebar.recent_trace_count, 4);
        assert_eq!(parsed.window_position.default_position.x.value, 10.0);
        assert_eq!(
            parsed.window_position.default_position.x.unit,
            WindowDimensionUnit::Percent
        );
        assert_eq!(
            parsed.window_position.default_position_mode,
            WindowPositionMode::Mouse
        );
        assert_eq!(parsed.window_position.position_offset.x, 24);
        assert_eq!(parsed.window_size.default_size.width.value, 1200.0);
        assert_eq!(
            parsed.window_size.default_size.width.unit,
            WindowDimensionUnit::Pixels
        );
        assert_eq!(parsed.zoom.default_zoom_level, 1.5);
        assert_eq!(parsed.zoom.on_startup, StartupBehavior::LastClosed);
        assert_eq!(parsed.typography.measure, 45.0);
        assert_eq!(parsed.typography.font_family, FontFamilyChoice::Serif);
        assert!(!parsed.reading.show_time);
        assert_eq!(parsed.zoom.on_new_window, NewWindowBehavior::LastFocused);
        assert_keybindings_empty(&parsed.keybindings);
    }

    #[test]
    fn test_config_without_zoom_section_uses_defaults() {
        // Empty JSON should deserialize to all defaults (including zoom)
        let json = r#"{}"#;
        let parsed: Config = serde_json::from_str(json).unwrap();

        assert_eq!(parsed.zoom.default_zoom_level, 1.0);
        assert_eq!(parsed.zoom.on_startup, StartupBehavior::Default);
        assert_eq!(parsed.zoom.on_new_window, NewWindowBehavior::Default);

        // Markdown defaults (they hold even when the section is missing)
        assert!(parsed.markdown.auto_link_urls);
        assert_eq!(parsed.markdown, RenderOptions::default());

        // Sidebar zoom and layout defaults
        assert_eq!(parsed.sidebar.default_zoom_level, 1.0);
        assert_eq!(parsed.sidebar.min_content_width, 640.0);
        assert_eq!(parsed.sidebar.recent_trace, RecentTrace::HiddenWhenSidebar);
        assert_eq!(parsed.sidebar.recent_trace_count, 6);
        assert_eq!(parsed.file_open, FileOpenBehavior::LastFocused);
        assert_eq!(parsed.typography, TypographyConfig::default());
        assert_eq!(parsed.reading, ReadingConfig::default());
    }

    #[test]
    fn test_config_file_open_deserialization() {
        let last_focused: Config = serde_json::from_str(r#"{"fileOpen":"last_focused"}"#).unwrap();
        assert_eq!(last_focused.file_open, FileOpenBehavior::LastFocused);

        let current_screen: Config =
            serde_json::from_str(r#"{"fileOpen":"current_screen"}"#).unwrap();
        assert_eq!(current_screen.file_open, FileOpenBehavior::CurrentScreen);
    }
}
