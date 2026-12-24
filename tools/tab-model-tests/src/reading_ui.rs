//! Render the actual Reading preferences and form controls with Dioxus SSR.
//! This checks component props and markup, not Windows event delivery or pixels.
use dioxus::prelude::*;
mod form_controls {
    mod theme_picker {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/theme_picker.rs"
        ));
    }
    pub use theme_picker::ThemePicker;
    mod reset_line {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/reset_line.rs"
        ));
    }
    pub use reset_line::ResetLine;
    mod choice_row {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/choice_row.rs"
        ));
    }
    mod option_cards {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/option_cards.rs"
        ));
    }
    mod preference_item {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/preference_item.rs"
        ));
    }
    mod slider_input {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/slider_input.rs"
        ));
    }
    mod toggle_row {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/form_controls/toggle_row.rs"
        ));
    }
    pub use choice_row::{ChoiceItem, ChoiceRow};
    pub use option_cards::{OptionCardItem, OptionCards};
    pub use preference_item::PreferenceItem;
    pub use slider_input::SliderInput;
    pub use toggle_row::ToggleRow;
}
mod tabs {
    pub mod appearance_tab {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/content/preferences_view/tabs/appearance_tab.rs"
        ));
    }
    pub mod reading_tab {
        include!(concat!(env!("OUT_DIR"), "/reading_tab.rs"));
    }
}

fn settings() -> Element {
    let config = use_signal(quietmark_config::Config::default);
    let current_zoom = use_signal(|| 1.0);
    rsx! { tabs::reading_tab::ReadingTab {config, window_id: 1, current_zoom} }
}
fn disabled_settings() -> Element {
    let config = use_signal(|| {
        let mut config = quietmark_config::Config::default();
        config.reading.full_screen.auto_hide_cursor = false;
        config
    });
    let current_zoom = use_signal(|| 1.0);
    rsx! { tabs::reading_tab::ReadingTab {config, window_id: 1, current_zoom} }
}
fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn light_selector() -> Element {
    let current_theme = use_signal(|| quietmark_types::Theme::Light);
    rsx! { crate::components::theme_selector::ThemeSelector { current_theme } }
}
fn dark_selector() -> Element {
    let current_theme = use_signal(|| quietmark_types::Theme::Dark);
    rsx! { crate::components::theme_selector::ThemeSelector { current_theme } }
}
#[test]
fn the_toolbar_theme_button_goes_straight_to_the_other_mode() {
    for (app, leads_to) in [
        (light_selector as fn() -> Element, "Switch to dark mode"),
        (dark_selector, "Switch to light mode"),
    ] {
        let html = render(app);
        assert_eq!(html.matches("<button").count(), 1);
        assert!(html.contains(&format!("title=\"{leads_to}\"")), "{html}");
        assert!(!html.contains("role=\"menu"));
    }
}
fn appearance() -> Element {
    let config = use_signal(quietmark_config::Config::default);
    rsx! { tabs::appearance_tab::AppearanceTab { config } }
}
#[test]
fn the_page_theme_is_chosen_apart_for_light_and_dark_mode() {
    let html = render(appearance);
    assert_eq!(html.matches("role=\"tab\"").count(), 2);
    assert!(html.contains("In light mode"));
    assert!(html.contains("In dark mode"));
    assert_eq!(html.matches("name=\"theme-light\"").count(), 4);
    assert!(!html.contains("name=\"theme-dark\""));
}
#[test]
fn appearance_offers_no_default_mode() {
    let html = render(appearance);
    assert!(!html.contains("name=\"theme-default\""));
    assert!(!html.contains("Follow system"));
    assert!(!html.contains("Auto"));
}
#[test]
fn settings_show_the_cursor_toggle_and_a_labelled_delay_control() {
    let html = render(settings);
    assert!(html.contains("Auto-hide mouse cursor"));
    assert!(html.contains("Hide cursor after"));
    assert!(html.contains("id=\"full-screen-cursor-delay\""));
    assert!(html.contains("for=\"full-screen-cursor-delay\""));
    assert!(html.contains("min=\"1\""));
    assert!(html.contains("max=\"10\""));
    assert!(!html.contains("Focus Mode"));
    assert!(!html.contains("Show changes"));
    assert!(!html.contains("Ignore whitespace"));
}
#[test]
fn turning_auto_hide_off_removes_the_delay_control() {
    let html = render(disabled_settings);
    assert!(html.contains("Auto-hide mouse cursor"));
    assert!(!html.contains("id=\"full-screen-cursor-delay\""));
}

#[test]
fn full_screen_depth_is_always_available_with_six_choices() {
    for app in [settings as fn() -> Element, disabled_settings] {
        let html = render(app);
        assert!(html.contains("Maximum Heading Level"));
        assert_eq!(
            html.matches("name=\"full-screen-max-heading-level\"")
                .count(),
            6
        );
        for level in 1..=6 {
            assert!(html.contains(&format!(">H{level}</span>")));
        }
    }
}
