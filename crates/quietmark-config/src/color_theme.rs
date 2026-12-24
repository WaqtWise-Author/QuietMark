use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A theme for the document page.
///
/// The interface around the page is always Beam, in light or dark mode; these
/// colour only the page. Each name has a matching token block in the generated
/// frontend stylesheet, and carries its light/dark prefix so native controls,
/// images and child views agree on which one it is.
///
/// The palettes QuietMark used to offer and no longer does are kept as aliases
/// of the default of the same mode: a configuration naming one still loads,
/// with everything else in it intact.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ColorTheme {
    #[default]
    LightBeam,
    #[serde(
        alias = "light_colorblind",
        alias = "light_tritanopia",
        alias = "light_solarized",
        alias = "light_gruvbox",
        alias = "light_rose_pine_dawn",
        alias = "light_catppuccin_latte"
    )]
    Light,
    LightBalancedContrast,
    LightHighContrast,
    DarkBeam,
    #[serde(
        alias = "dark_dimmed",
        alias = "dark_colorblind",
        alias = "dark_tritanopia",
        alias = "dark_nord",
        alias = "dark_gruvbox"
    )]
    Dark,
    DarkBalancedContrast,
    DarkHighContrast,
}

impl ColorTheme {
    /// Display order, with each balanced contrast between its two sources.
    pub const ALL: [Self; 8] = [
        Self::LightBeam,
        Self::Light,
        Self::LightBalancedContrast,
        Self::LightHighContrast,
        Self::DarkBeam,
        Self::Dark,
        Self::DarkBalancedContrast,
        Self::DarkHighContrast,
    ];

    /// The name the frontend knows this theme by, in `data-theme`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LightBeam => "light_beam",
            Self::Light => "light",
            Self::LightBalancedContrast => "light_balanced_contrast",
            Self::LightHighContrast => "light_high_contrast",
            Self::DarkBeam => "dark_beam",
            Self::Dark => "dark",
            Self::DarkBalancedContrast => "dark_balanced_contrast",
            Self::DarkHighContrast => "dark_high_contrast",
        }
    }

    /// How the theme presents itself in the interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::LightBeam => "Beam Light",
            Self::Light => "Light default",
            Self::LightBalancedContrast => "Light Balanced Contrast",
            Self::LightHighContrast => "Light high contrast",
            Self::DarkBeam => "Beam Dark",
            Self::Dark => "Dark default",
            Self::DarkBalancedContrast => "Dark Balanced Contrast",
            Self::DarkHighContrast => "Dark high contrast",
        }
    }

    /// Whether the theme paints a dark canvas.
    ///
    /// A light theme is a legitimate choice for dark mode, so this asks the
    /// theme, never the mode it was chosen for. The stylesheet decides the
    /// same way, off the name.
    pub fn is_dark(self) -> bool {
        self.as_str().starts_with("dark")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn a_palette_no_longer_offered_becomes_the_default_of_its_mode() {
        for (names, expected) in [
            (
                &[
                    "light_colorblind",
                    "light_tritanopia",
                    "light_solarized",
                    "light_gruvbox",
                    "light_rose_pine_dawn",
                    "light_catppuccin_latte",
                ][..],
                ColorTheme::Light,
            ),
            (
                &[
                    "dark_dimmed",
                    "dark_colorblind",
                    "dark_tritanopia",
                    "dark_nord",
                    "dark_gruvbox",
                ][..],
                ColorTheme::Dark,
            ),
        ] {
            for name in names {
                let loaded: ColorTheme = serde_json::from_str(&format!("\"{name}\"")).unwrap();
                assert_eq!(loaded, expected, "{name}");
            }
        }
    }

    #[test]
    fn darkness_follows_the_name() {
        assert!(ColorTheme::DarkBeam.is_dark());
        assert!(!ColorTheme::LightHighContrast.is_dark());
        assert_eq!(ColorTheme::ALL.iter().filter(|t| t.is_dark()).count(), 4);
    }
}
