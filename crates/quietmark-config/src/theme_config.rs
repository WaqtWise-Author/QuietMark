use super::behavior::{NewWindowBehavior, StartupBehavior};
use crate::color_theme::ColorTheme;
use quietmark_types::Theme;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Configuration for theme-related settings
///
/// `lightTheme` and `darkTheme` carry their own defaults because a
/// configuration written before they existed omits them, and because the dark
/// slot defaults to something other than [`ColorTheme::default`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeConfig {
    /// Default theme preference
    pub default_theme: Theme,
    /// Which colour palette to paint in light mode
    #[serde(default)]
    pub light_theme: ColorTheme,
    /// Which colour palette to paint in dark mode
    #[serde(default = "dark_theme_default")]
    pub dark_theme: ColorTheme,
    /// Icon enlargement above the original size: 0 is original, 100 is double.
    #[serde(default)]
    #[schemars(range(min = 0, max = 100))]
    pub icon_size: f64,
    /// Behavior on app startup: "default" or "last_closed"
    pub on_startup: StartupBehavior,
    /// Behavior when opening a new window: "default" or "last_focused"
    pub on_new_window: NewWindowBehavior,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            default_theme: Theme::Light,
            light_theme: ColorTheme::Light,
            dark_theme: dark_theme_default(),
            icon_size: 0.0,
            on_startup: StartupBehavior::default(),
            on_new_window: NewWindowBehavior::default(),
        }
    }
}

/// Whole percentages; hand-edited files cannot produce invalid CSS or overflow.
pub fn normalize_icon_size(value: f64) -> f64 {
    if value.is_finite() {
        value.round().clamp(0.0, 100.0)
    } else {
        0.0
    }
}

impl ThemeConfig {
    /// Shared by initial window HTML and the live interface update.
    pub fn icon_scale(&self) -> f64 {
        1.0 + normalize_icon_size(self.icon_size) / 100.0
    }
}

fn dark_theme_default() -> ColorTheme {
    ColorTheme::Dark
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configuration_written_before_the_theme_choice_still_loads() {
        let config: ThemeConfig = serde_json::from_str(
            r#"{"defaultTheme":"dark","onStartup":"default","onNewWindow":"default"}"#,
        )
        .unwrap();
        assert_eq!(config.light_theme, ColorTheme::Light);
        assert_eq!(config.dark_theme, ColorTheme::Dark);
        assert_eq!(config.icon_size, 0.0);
    }

    #[test]
    fn icon_size_round_trips_and_hand_edits_remain_bounded() {
        for percent in [0.0, 50.0, 100.0] {
            let config = ThemeConfig {
                icon_size: percent,
                ..ThemeConfig::default()
            };
            let saved = serde_json::to_string(&config).unwrap();
            assert_eq!(serde_json::from_str::<ThemeConfig>(&saved).unwrap(), config);
            assert_eq!(config.icon_scale(), 1.0 + percent / 100.0);
        }
        for (value, expected) in [
            (-1.0, 0.0),
            (50.6, 51.0),
            (400.0, 100.0),
            (f64::NAN, 0.0),
            (f64::INFINITY, 0.0),
            (f64::NEG_INFINITY, 0.0),
        ] {
            assert_eq!(normalize_icon_size(value), expected);
            assert!((1.0..=2.0).contains(
                &ThemeConfig {
                    icon_size: value,
                    ..ThemeConfig::default()
                }
                .icon_scale()
            ));
        }
    }
}
