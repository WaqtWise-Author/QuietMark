use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How the reading of a document is measured and shown, and what QuietMark marks
/// on it beyond what it says.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct ReadingConfig {
    /// Document margins used only in distraction-free full screen.
    pub full_screen: crate::FullScreenConfig,
    /// Show how long a document takes to read, and how long is left, in the header.
    pub show_time: bool,
    /// Words read per minute, for scripts written in words.
    #[schemars(range(min = 1))]
    pub words_per_minute: u32,
    /// Documents shorter than this many minutes show no reading time.
    pub min_minutes: u32,
}

impl Default for ReadingConfig {
    fn default() -> Self {
        Self {
            full_screen: crate::FullScreenConfig::default(),
            show_time: true,
            words_per_minute: 230,
            min_minutes: 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_field_takes_its_default() {
        let parsed: ReadingConfig = serde_json::from_str(r#"{"wordsPerMinute": 300}"#).unwrap();
        assert_eq!(
            parsed,
            ReadingConfig {
                words_per_minute: 300,
                ..ReadingConfig::default()
            }
        );
    }

    #[test]
    fn it_survives_a_round_trip() {
        let config = ReadingConfig {
            full_screen: crate::FullScreenConfig::default(),
            show_time: false,
            words_per_minute: 180,
            min_minutes: 5,
        };
        let json = serde_json::to_string(&config).unwrap();
        assert_eq!(
            json,
            r#"{"fullScreen":{"leftMargin":3.0,"rightMargin":3.0,"autoHideCursor":true,"cursorHideDelaySeconds":3,"maxHeadingLevel":6},"showTime":false,"wordsPerMinute":180,"minMinutes":5}"#
        );
        assert_eq!(
            serde_json::from_str::<ReadingConfig>(&json).unwrap(),
            config
        );
    }
}
