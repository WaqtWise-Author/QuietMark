use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// An original GitHub theme or an QuietMark reading-palette adaptation.
///
/// Each name has a matching token block in the generated frontend stylesheet.
/// Original GitHub identifiers are preserved. Reading adaptations keep the
/// same light/dark prefix so native controls, images and child views agree.
///
/// GitHub also ships a high-contrast pairing for the dimmed and colour-vision
/// themes, applied when the operating system asks for increased contrast.
/// Those are not offered as choices, here or on GitHub.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    #[default]
    Light,
    LightBalancedContrast,
    LightHighContrast,
    LightColorblind,
    LightTritanopia,
    Dark,
    DarkDimmed,
    DarkHighContrast,
    DarkColorblind,
    DarkTritanopia,
    LightSolarized,
    LightGruvbox,
    LightRosePineDawn,
    LightCatppuccinLatte,
    DarkNord,
    DarkGruvbox,
}

impl ColorTheme {
    /// Display order, with balanced contrast between its two source palettes.
    pub const ALL: [Self; 16] = [
        Self::Light,
        Self::LightBalancedContrast,
        Self::LightHighContrast,
        Self::LightColorblind,
        Self::LightTritanopia,
        Self::Dark,
        Self::DarkDimmed,
        Self::DarkHighContrast,
        Self::DarkColorblind,
        Self::DarkTritanopia,
        Self::LightSolarized,
        Self::LightGruvbox,
        Self::LightRosePineDawn,
        Self::LightCatppuccinLatte,
        Self::DarkNord,
        Self::DarkGruvbox,
    ];

    /// The name the frontend knows this theme by, in `data-theme`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::LightBalancedContrast => "light_balanced_contrast",
            Self::LightHighContrast => "light_high_contrast",
            Self::LightColorblind => "light_colorblind",
            Self::LightTritanopia => "light_tritanopia",
            Self::Dark => "dark",
            Self::DarkDimmed => "dark_dimmed",
            Self::DarkHighContrast => "dark_high_contrast",
            Self::DarkColorblind => "dark_colorblind",
            Self::DarkTritanopia => "dark_tritanopia",
            Self::LightSolarized => "light_solarized",
            Self::LightGruvbox => "light_gruvbox",
            Self::LightRosePineDawn => "light_rose_pine_dawn",
            Self::LightCatppuccinLatte => "light_catppuccin_latte",
            Self::DarkNord => "dark_nord",
            Self::DarkGruvbox => "dark_gruvbox",
        }
    }

    /// How the theme presents itself in the interface, in GitHub's wording.
    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light default",
            Self::LightBalancedContrast => "Light Balanced Contrast",
            Self::LightHighContrast => "Light high contrast",
            Self::LightColorblind => "Light Protanopia & Deuteranopia",
            Self::LightTritanopia => "Light Tritanopia",
            Self::Dark => "Dark default",
            Self::DarkDimmed => "Dark dimmed",
            Self::DarkHighContrast => "Dark high contrast",
            Self::DarkColorblind => "Dark Protanopia & Deuteranopia",
            Self::DarkTritanopia => "Dark Tritanopia",
            Self::LightSolarized => "Solarized Light",
            Self::LightGruvbox => "Gruvbox Light",
            Self::LightRosePineDawn => "Rosé Pine Dawn",
            Self::LightCatppuccinLatte => "Catppuccin Latte",
            Self::DarkNord => "Nord",
            Self::DarkGruvbox => "Gruvbox Dark",
        }
    }

    /// A short palette description for the extra choices, without health claims.
    pub fn description(self) -> Option<&'static str> {
        match self {
            Self::LightBalancedContrast => Some("Between default and high contrast"),
            Self::LightSolarized => Some("Warm ivory, blue accents"),
            Self::LightGruvbox => Some("Golden parchment, earthy ink"),
            Self::LightRosePineDawn => Some("Rose-tinted paper, muted violet"),
            Self::LightCatppuccinLatte => Some("Cool grey, purple accents"),
            Self::DarkNord => Some("Blue-grey night, frost accents"),
            Self::DarkGruvbox => Some("Warm charcoal, cream text"),
            _ => None,
        }
    }

    /// Whether the theme paints a dark canvas.
    ///
    /// A light theme is a legitimate choice for dark mode — GitHub offers the
    /// whole list in both slots — so this asks the theme, never the mode it
    /// was chosen for. The stylesheet decides the same way, off the name.
    pub fn is_dark(self) -> bool {
        self.as_str().starts_with("dark")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_the_frontend_name() {
        assert_eq!(
            serde_json::to_string(&ColorTheme::DarkDimmed).unwrap(),
            r#""dark_dimmed""#
        );
        assert_eq!(
            serde_json::to_string(&ColorTheme::LightHighContrast).unwrap(),
            r#""light_high_contrast""#
        );
    }

    #[test]
    fn every_theme_is_offered_exactly_once() {
        let mut names: Vec<_> = ColorTheme::ALL.iter().map(|t| t.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), ColorTheme::ALL.len());
    }

    #[test]
    fn every_palette_survives_config_serialization() {
        for theme in ColorTheme::ALL {
            let json = serde_json::to_string(&theme).unwrap();
            assert_eq!(json, format!("\"{}\"", theme.as_str()));
            assert_eq!(serde_json::from_str::<ColorTheme>(&json).unwrap(), theme);
        }
    }

    #[test]
    fn darkness_follows_the_name() {
        assert!(ColorTheme::DarkTritanopia.is_dark());
        assert!(!ColorTheme::LightHighContrast.is_dark());
    }
}
