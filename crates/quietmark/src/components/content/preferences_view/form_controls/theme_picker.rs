use crate::text::t;
use dioxus::prelude::*;

use super::ResetLine;
use crate::components::icon::{Icon, IconName};
use crate::config::ColorTheme;

/// A radio group of themes, each card showing the palette it selects.
///
/// The swatch is not a picture of the theme, it is the theme: the card carries
/// `data-theme`, so the same token block that would paint the whole app paints
/// these few boxes instead. A reader can therefore tell balanced from high
/// contrast without applying either.
///
/// Only the themes matching this slot are shown at first. Picking a light
/// theme for dark mode is allowed, but it is a rare thing to want; start with the palettes that match the slot.
#[component]
pub fn ThemePicker(
    name: String,
    selected: ColorTheme,
    /// Whether this slot paints dark mode.
    dark_mode: bool,
    on_change: EventHandler<ColorTheme>,
    /// The theme QuietMark ships in this slot.
    shipped: Option<ColorTheme>,
) -> Element {
    let reset_to = shipped
        .filter(|shipped| shipped != &selected)
        .map(theme_label);

    let (matching, others): (Vec<ColorTheme>, Vec<ColorTheme>) = ColorTheme::ALL
        .into_iter()
        .partition(|theme| theme.is_dark() == dark_mode);

    // A theme already chosen from the other side has to stay visible, so it
    // cannot be folded away again.
    let pinned_open = selected.is_dark() != dark_mode;
    let mut expanded = use_signal(|| pinned_open);
    let showing_others = pinned_open || expanded();

    rsx! {
        div {
            class: "option-cards theme-cards",
            for theme in matching {
                ThemeCard { key: "{theme.as_str()}", name: name.clone(), theme, selected, on_change }
            }
            if showing_others {
                for theme in others {
                    ThemeCard { key: "{theme.as_str()}", name: name.clone(), theme, selected, on_change }
                }
            }
        }
        if !pinned_open {
            button {
                r#type: "button",
                class: "theme-cards-toggle",
                onclick: move |_| expanded.toggle(),
                if showing_others {
                    if dark_mode {
                        {t!("preferences.controls.hide_light_themes").to_string()}
                    } else {
                        {t!("preferences.controls.hide_dark_themes").to_string()}
                    }
                } else if dark_mode {
                    {t!("preferences.controls.show_light_themes").to_string()}
                } else {
                    {t!("preferences.controls.show_dark_themes").to_string()}
                }
            }
        }
        ResetLine {
            shipped: reset_to,
            on_reset: move |_| {
                if let Some(shipped) = shipped {
                    on_change.call(shipped);
                }
            },
        }
    }
}

#[component]
fn ThemeCard(
    name: String,
    theme: ColorTheme,
    selected: ColorTheme,
    on_change: EventHandler<ColorTheme>,
) -> Element {
    rsx! {
        label {
            class: "option-card theme-card",
            class: if theme == selected { "selected" },
            input {
                r#type: "radio",
                aria_label: theme_label(theme),
                name: "{name}",
                checked: theme == selected,
                onchange: move |_| on_change.call(theme),
            }
            span {
                class: "theme-preview",
                "data-theme": theme.as_str(),
                "aria-hidden": "true",
                span { class: "theme-preview-letters", "Aa" }
                span { class: "theme-preview-line" }
                // The semantic hues on the ground code is set on, which is
                // where the themes actually differ.
                span {
                    class: "theme-preview-hues",
                    span { class: "theme-preview-hue theme-preview-hue--accent" }
                    span { class: "theme-preview-hue theme-preview-hue--second" }
                    span { class: "theme-preview-hue theme-preview-hue--third" }
                    span { class: "theme-preview-hue theme-preview-hue--fourth" }
                }
            }
            if theme == selected {
                span { class: "theme-card-check", Icon { name: IconName::Check, size: 18 } }
            }
            span { class: "option-card-title", "{theme_label(theme)}" }
        }
    }
}

/// The theme's name in the interface language. [`ColorTheme::label`] stays
/// English because the CLI and the schema read it too.
fn theme_label(theme: ColorTheme) -> String {
    match theme {
        ColorTheme::LightBeam => t!("preferences.themes.light_beam"),
        ColorTheme::Light => t!("preferences.themes.light"),
        ColorTheme::LightBalancedContrast => t!("preferences.themes.light_balanced_contrast"),
        ColorTheme::LightHighContrast => t!("preferences.themes.light_high_contrast"),
        ColorTheme::DarkBeam => t!("preferences.themes.dark_beam"),
        ColorTheme::Dark => t!("preferences.themes.dark"),
        ColorTheme::DarkBalancedContrast => t!("preferences.themes.dark_balanced_contrast"),
        ColorTheme::DarkHighContrast => t!("preferences.themes.dark_high_contrast"),
    }
    .to_string()
}
