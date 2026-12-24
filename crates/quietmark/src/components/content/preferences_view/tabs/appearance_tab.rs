use super::super::form_controls::{PreferenceItem, SliderInput, ThemePicker};
use crate::config::{normalize_icon_size, Config};
use crate::text::t;
use dioxus::prelude::*;

/// How large the interface is drawn, and which theme the page is read in.
///
/// Light or dark is not asked here: the button in the toolbar changes it, and
/// the next start keeps it. The rest of the window is always Beam, so the
/// themes below are about the document and nothing else.
#[component]
pub fn AppearanceTab(
    config: Signal<Config>,
    /// The mode this window is in: the page theme shown first is its own.
    #[props(default)]
    dark_mode: bool,
) -> Element {
    let theme = config.read().theme.clone();
    let defaults = Config::default().theme;
    let mut for_dark = use_signal(|| dark_mode);
    let choosing_dark = for_dark();

    rsx! {
        div {
            class: "preferences-pane",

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

            section {
                class: "page-theme",
                "aria-labelledby": "page-theme-title",
                div {
                    class: "page-theme-head",
                    div {
                        class: "page-theme-text",
                        h3 { id: "page-theme-title", class: "preference-section-title", {t!("preferences.appearance.page_theme.title").to_string()} }
                        p { class: "preference-description", {t!("preferences.appearance.page_theme.description").to_string()} }
                    }
                    div {
                        class: "segmented",
                        role: "tablist",
                        "aria-labelledby": "page-theme-title",
                        for (dark, label) in [
                            (false, t!("preferences.appearance.page_theme.in_light").to_string()),
                            (true, t!("preferences.appearance.page_theme.in_dark").to_string()),
                        ] {
                            button {
                                r#type: "button",
                                role: "tab",
                                class: "segmented-option",
                                class: if dark == choosing_dark { "active" },
                                "aria-selected": dark == choosing_dark,
                                "aria-controls": "page-theme-choices",
                                onclick: move |_| for_dark.set(dark),
                                "{label}"
                            }
                        }
                    }
                }
                div {
                    id: "page-theme-choices",
                    role: "tabpanel",
                    if choosing_dark {
                        ThemePicker {
                            key: "{choosing_dark}",
                            name: "theme-dark".to_string(),
                            dark_mode: true,
                            selected: theme.dark_theme,
                            on_change: move |new_theme| {
                                config.write().theme.dark_theme = new_theme;
                            },
                            shipped: Some(defaults.dark_theme),
                        }
                    } else {
                        ThemePicker {
                            key: "{choosing_dark}",
                            name: "theme-light".to_string(),
                            dark_mode: false,
                            selected: theme.light_theme,
                            on_change: move |new_theme| {
                                config.write().theme.light_theme = new_theme;
                            },
                            shipped: Some(defaults.light_theme),
                        }
                    }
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
