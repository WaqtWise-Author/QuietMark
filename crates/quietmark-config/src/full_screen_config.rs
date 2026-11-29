use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Physical left/right space around the document, as a percentage of its viewport.
pub const MIN_FULL_SCREEN_MARGIN: f64 = 0.0;
pub const MAX_FULL_SCREEN_MARGIN: f64 = 25.0;
pub const DEFAULT_FULL_SCREEN_MARGIN: f64 = 3.0;

/// Saved reading preferences; entering full screen itself remains per-window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct FullScreenConfig {
    /// Left margin in percent. Reduced on narrow displays to keep text readable.
    #[schemars(range(min = 0, max = 25))]
    pub left_margin: f64,
    /// Right margin in percent. Independent of the Contents overlay.
    #[schemars(range(min = 0, max = 25))]
    pub right_margin: f64,
    /// Hide an idle mouse pointer only while reading in distraction-free full screen.
    pub auto_hide_cursor: bool,
    /// Idle seconds before hiding the pointer, from 1 to 10.
    #[schemars(range(min = 1, max = 10))]
    pub cursor_hide_delay_seconds: u32,
    /// Deepest heading shown in the Full Screen Contents, from H1 to H6.
    #[schemars(range(min = 1, max = 6))]
    pub max_heading_level: u32,
}

impl Default for FullScreenConfig {
    fn default() -> Self {
        Self {
            left_margin: DEFAULT_FULL_SCREEN_MARGIN,
            right_margin: DEFAULT_FULL_SCREEN_MARGIN,
            auto_hide_cursor: true,
            cursor_hide_delay_seconds: 3,
            max_heading_level: 6,
        }
    }
}

/// Whole percentages, including safe values for hand-edited configuration.
pub fn normalize_full_screen_margin(value: f64) -> f64 {
    if value.is_finite() {
        value
            .round()
            .clamp(MIN_FULL_SCREEN_MARGIN, MAX_FULL_SCREEN_MARGIN)
    } else {
        DEFAULT_FULL_SCREEN_MARGIN
    }
}

impl FullScreenConfig {
    /// The effective Contents depth; normal reading always shows all headings.
    pub fn contents_max_heading_level(&self, full_screen: bool) -> u32 {
        if full_screen {
            self.max_heading_level.clamp(1, 6)
        } else {
            6
        }
    }

    pub fn cursor_hide_delay_ms(&self) -> u32 {
        if self.auto_hide_cursor {
            self.cursor_hide_delay_seconds.clamp(1, 10) * 1000
        } else {
            0
        }
    }

    /// Variables are inert outside distraction-free full screen. Percentages
    /// resolve inside the zoom wrapper, so their visible share stays constant.
    pub fn css_declarations(&self) -> String {
        format!(
            "--full-screen-margin-left: {}%; --full-screen-margin-right: {}%;",
            normalize_full_screen_margin(self.left_margin),
            normalize_full_screen_margin(self.right_margin),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    #[test]
    fn older_and_partial_preferences_keep_safe_independent_defaults() {
        let old: Config = serde_json::from_str(r#"{"reading":{"showTime":false}}"#).unwrap();
        assert_eq!(old.reading.full_screen, FullScreenConfig::default());
        let partial: Config =
            serde_json::from_str(r#"{"reading":{"fullScreen":{"leftMargin":12}}}"#).unwrap();
        assert_eq!(partial.reading.full_screen.left_margin, 12.0);
        assert_eq!(partial.reading.full_screen.right_margin, 3.0);
        let json = serde_json::to_string(&partial).unwrap();
        assert_eq!(serde_json::from_str::<Config>(&json).unwrap(), partial);
    }

    #[test]
    fn cursor_preferences_default_round_trip_and_stay_in_bounds() {
        let defaults = FullScreenConfig::default();
        assert!(defaults.auto_hide_cursor);
        assert_eq!(defaults.cursor_hide_delay_ms(), 3000);
        for (seconds, milliseconds) in [(0, 1000), (1, 1000), (3, 3000), (10, 10000), (999, 10000)]
        {
            let config = FullScreenConfig {
                cursor_hide_delay_seconds: seconds,
                ..defaults.clone()
            };
            assert_eq!(config.cursor_hide_delay_ms(), milliseconds);
        }
        let off: FullScreenConfig =
            serde_json::from_str(r#"{"autoHideCursor":false,"cursorHideDelaySeconds":8}"#).unwrap();
        assert_eq!(off.cursor_hide_delay_ms(), 0);
        assert_eq!(off.cursor_hide_delay_seconds, 8);
        let saved = serde_json::to_string(&off).unwrap();
        assert_eq!(
            serde_json::from_str::<FullScreenConfig>(&saved).unwrap(),
            off
        );
    }

    #[test]
    fn contents_depth_defaults_round_trips_and_is_full_screen_only() {
        let old: FullScreenConfig = serde_json::from_str(r#"{"leftMargin":12}"#).unwrap();
        assert_eq!(old.max_heading_level, 6);
        for (input, expected) in [
            (0, 1),
            (1, 1),
            (2, 2),
            (3, 3),
            (4, 4),
            (5, 5),
            (6, 6),
            (99, 6),
        ] {
            let config: FullScreenConfig =
                serde_json::from_value(serde_json::json!({"maxHeadingLevel": input})).unwrap();
            assert_eq!(config.contents_max_heading_level(true), expected);
            assert_eq!(config.contents_max_heading_level(false), 6);
            let saved = serde_json::to_value(&config).unwrap();
            assert_eq!(saved["maxHeadingLevel"], input);
            assert_eq!(
                serde_json::from_value::<FullScreenConfig>(saved).unwrap(),
                config
            );
        }
    }

    #[test]
    fn manual_values_cannot_escape_the_layout_limits() {
        for (input, expected) in [
            (-20.0, 0.0),
            (0.0, 0.0),
            (8.6, 9.0),
            (25.0, 25.0),
            (300.0, 25.0),
            (f64::NAN, 3.0),
            (f64::INFINITY, 3.0),
            (f64::NEG_INFINITY, 3.0),
        ] {
            assert_eq!(normalize_full_screen_margin(input), expected);
        }
        assert_eq!(
            FullScreenConfig {
                left_margin: -20.0,
                right_margin: 100.0,
                ..Default::default()
            }
            .css_declarations(),
            "--full-screen-margin-left: 0%; --full-screen-margin-right: 25%;"
        );
    }
}
