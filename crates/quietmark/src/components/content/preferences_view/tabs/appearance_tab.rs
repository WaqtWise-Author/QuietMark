use super::super::form_controls::{
    OptionCardItem, OptionCards, PreferenceItem, SliderInput, ThemePicker,
};
use crate::components::icon::IconName;
use crate::config::{normalize_icon_size, Config};
use crate::text::t;
use crate::theme::{preview_theme, Theme};
use dioxus::prelude::*;

/// The theme the window uses.
///
/// What the window does with the theme on the next startup, or in the next
/// window, is asked once for everything in [`super::startup_tab`] rather than
/// again here.
#[component]
pub fn AppearanceTab(config: Signal<Config>) -> Element {
    let theme = config.read().theme.clone();
    let defaults = Config::default().theme;

    rsx! {
        div {
            class: "preferences-pane",

            h3 { class: "preference-section-title", {t!("preferences.appearance.mode.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.appearance.mode.default_theme.label").to_string(),
                description: t!("preferences.appearance.mode.default_theme.description").to_string(),
                OptionCards {
                    name: "theme-default".to_string(),
                    options: vec![
                        OptionCardItem {
                            value: Theme::Light,
                            icon: Some(IconName::Sun),
                            title: t!("preferences.appearance.mode.default_theme.light").to_string(),
                            description: None,
                        },
                        OptionCardItem {
                            value: Theme::Dark,
                            icon: Some(IconName::Moon),
                            title: t!("preferences.appearance.mode.default_theme.dark").to_string(),
                            description: None,
                        },
                    ],
                    selected: theme.default_theme,
                    on_change: move |new_theme| {
                        crate::theme::clear_theme_preview();
                        config.write().theme.default_theme = new_theme;
                    },
                    shipped: Some(defaults.default_theme),
                }
            }

            h3 { class: "preference-section-title", {t!("preferences.appearance.interface.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.appearance.icon_size.label").to_string(),
                description: t!("preferences.appearance.icon_size.description").to_string(),
                control_id: "interface-icon-size".to_string(),
                SliderInput {
                    id: "interface-icon-size".to_string(),
                    label: t!("preferences.appearance.icon_size.label").to_string(),
                    value: normalize_icon_size(theme.icon_size),
                    min: 0.0,
                    max: 100.0,
                    step: 1.0,
                    unit: "%".to_string(),
                    shipped: Some(defaults.icon_size),
                    on_change: move |value| {
                        config.write().theme.icon_size = normalize_icon_size(value);
                    },
                }
            }

            h3 { class: "preference-section-title", {t!("preferences.appearance.themes.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.appearance.themes.light.label").to_string(),
                description: t!("preferences.appearance.themes.light.description").to_string(),
                ThemePicker {
                    name: "theme-light".to_string(),
                    dark_mode: false,
                    selected: theme.light_theme,
                    on_change: move |new_theme| {
                        config.write().theme.light_theme = new_theme;
                        preview_theme(new_theme);
                    },
                    shipped: Some(defaults.light_theme),
                }
            }

            PreferenceItem {
                label: t!("preferences.appearance.themes.dark.label").to_string(),
                description: t!("preferences.appearance.themes.dark.description").to_string(),
                ThemePicker {
                    name: "theme-dark".to_string(),
                    dark_mode: true,
                    selected: theme.dark_theme,
                    on_change: move |new_theme| {
                        config.write().theme.dark_theme = new_theme;
                        preview_theme(new_theme);
                    },
                    shipped: Some(defaults.dark_theme),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::Mutation;
    use std::{cell::Cell, rc::Rc};

    thread_local! {
        static DRAFT: Cell<Option<Signal<Config>>> = const { Cell::new(None) };
    }

    fn appearance() -> Element {
        let config = use_signal(Config::default);
        DRAFT.with(|slot| slot.set(Some(config)));
        rsx! { AppearanceTab { config } }
    }

    #[test]
    fn icon_control_is_named_bounded_and_edits_the_saved_draft() {
        dioxus::html::set_event_converter(Box::new(dioxus::html::SerializedHtmlEventConverter));
        let mut dom = VirtualDom::new(appearance);
        let initial = dom.rebuild_to_vec();
        let inputs: Vec<_> = initial
            .edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == "input" => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(inputs.len(), 2, "range and numeric alternative");
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("for=\"interface-icon-size\""));
        assert!(html.contains("aria-label=\"Icon size\""));
        assert!(html.contains("min=\"0\""));
        assert!(html.contains("max=\"100\""));
        for (id, typed, expected) in [
            (inputs[0], "50", 50.0),
            (inputs[0], "1000", 100.0),
            (inputs[1], "25", 25.0),
            (inputs[1], "1000", 25.0), // wait for blur instead of interrupting typing
            (inputs[1], "0", 0.0),
        ] {
            let data = dioxus::html::PlatformEventData::new(Box::new(
                dioxus::html::SerializedFormData::new(typed.into(), vec![]),
            ));
            dom.runtime().handle_event(
                "input",
                Event::new(Rc::new(data) as Rc<dyn std::any::Any>, true),
                id,
            );
            dom.render_immediate_to_vec();
            let draft = DRAFT.with(|slot| slot.get().unwrap());
            assert_eq!(draft.read().theme.icon_size, expected);
            let saved = serde_json::to_value(draft.read().clone()).unwrap();
            assert_eq!(saved["theme"]["iconSize"], expected);
        }
    }
}
