use super::super::form_controls::{
    ChoiceItem, ChoiceRow, OptionCardItem, OptionCards, PreferenceItem, SliderInput, ToggleRow,
};
use crate::config::{
    normalize_content_zoom, normalize_font_size, normalize_full_screen_margin,
    normalize_line_height, normalize_measure, Config, FontFamilyChoice, RecentTrace,
    LINE_HEIGHT_STEP, MAX_CONTENT_ZOOM, MAX_FONT_SIZE, MAX_FULL_SCREEN_MARGIN, MAX_LINE_HEIGHT,
    MAX_MEASURE, MIN_CONTENT_WIDTH_RANGE, MIN_CONTENT_ZOOM, MIN_FONT_SIZE, MIN_FULL_SCREEN_MARGIN,
    MIN_LINE_HEIGHT, MIN_MEASURE, ZOOM_STEP,
};
use crate::events::SET_CONTENT_ZOOM_IN_WINDOW;
use crate::text::t;
use dioxus::desktop::tao::window::WindowId;
use dioxus::prelude::*;

/// Line lengths offered by name. Standard is the measure most books settle
/// on; Wide is the length the page has always had.
fn measure_presets() -> [(String, f64); 3] {
    [
        (
            t!("preferences.reading.typography.presets.narrow").to_string(),
            40.0,
        ),
        (
            t!("preferences.reading.typography.presets.standard").to_string(),
            50.0,
        ),
        (
            t!("preferences.reading.typography.presets.wide").to_string(),
            60.0,
        ),
    ]
}

const SAMPLE_LATIN: &str = "The quick brown fox jumps over the lazy dog. A line that runs too long loses the eye on its way back to the start of the next; one that is too short breaks the sentence into pieces.";

/// Approximate English characters on a line at the selected measure.
fn measure_hint(measure: f64) -> String {
    let characters = normalize_measure(measure) as u32 * 2;
    t!(
        "preferences.reading.typography.measure.hint",
        characters = characters
    )
    .to_string()
}

/// The page itself: how large it is set, how much width it keeps, and what is
/// left in the margin beside it.
#[component]
pub fn ReadingTab(
    config: Signal<Config>,
    /// The window the "Current Settings" section acts on.
    window_id: WindowId,
    /// That window's zoom level, which this pane both shows and sets.
    mut current_zoom: Signal<f64>,
) -> Element {
    let zoom_cfg = config.read().zoom.clone();
    let sidebar_cfg = config.read().sidebar.clone();
    let typography_cfg = config.read().typography.clone();
    let reading_cfg = config.read().reading.clone();
    let defaults = Config::default();

    rsx! {
        div {
            class: "preferences-pane",

            h3 { class: "preference-section-title", {t!("preferences.reading.current.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.reading.current.zoom.label").to_string(),
                description: t!("preferences.reading.current.zoom.description").to_string(),
                SliderInput {
                    value: current_zoom(),
                    min: MIN_CONTENT_ZOOM,
                    max: MAX_CONTENT_ZOOM,
                    step: ZOOM_STEP,
                    unit: "x".to_string(),
                    decimals: 1,
                    on_change: move |new_zoom| {
                        let normalized = normalize_content_zoom(new_zoom);
                        current_zoom.set(normalized);
                        let _ = SET_CONTENT_ZOOM_IN_WINDOW.send((window_id, normalized));
                    },
                    default_value: Some(zoom_cfg.default_zoom_level),
                }
            }

            h3 { class: "preference-section-title", {t!("preferences.reading.defaults.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.reading.defaults.zoom.label").to_string(),
                description: t!("preferences.reading.defaults.zoom.description").to_string(),
                SliderInput {
                    value: zoom_cfg.default_zoom_level,
                    min: MIN_CONTENT_ZOOM,
                    max: MAX_CONTENT_ZOOM,
                    step: ZOOM_STEP,
                    unit: "x".to_string(),
                    decimals: 1,
                    on_change: move |new_zoom| {
                        config.write().zoom.default_zoom_level = new_zoom;
                    },
                    current_value: Some(current_zoom()),
                    shipped: Some(defaults.zoom.default_zoom_level),
                }
            }

            PreferenceItem {
                label: t!("preferences.reading.defaults.min_content_width.label").to_string(),
                description: t!("preferences.reading.defaults.min_content_width.description").to_string(),
                SliderInput {
                    value: sidebar_cfg.min_content_width,
                    min: *MIN_CONTENT_WIDTH_RANGE.start(),
                    max: *MIN_CONTENT_WIDTH_RANGE.end(),
                    step: 10.0,
                    unit: "px".to_string(),
                    on_change: move |new_width| {
                        config.write().sidebar.min_content_width = new_width;
                    },
                    shipped: Some(defaults.sidebar.min_content_width),
                }
            }

            h3 { class: "preference-section-title", {t!("preferences.reading.full_screen.title").to_string()} }
            p { class: "preference-description", {t!("preferences.reading.full_screen.description").to_string()} }

            PreferenceItem {
                label: t!("preferences.reading.full_screen.left.label").to_string(),
                description: t!("preferences.reading.full_screen.left.description").to_string(),
                control_id: "full-screen-left-margin".to_string(),
                SliderInput {
                    id: "full-screen-left-margin".to_string(),
                    label: t!("preferences.reading.full_screen.left.label").to_string(),
                    value: normalize_full_screen_margin(reading_cfg.full_screen.left_margin),
                    min: MIN_FULL_SCREEN_MARGIN,
                    max: MAX_FULL_SCREEN_MARGIN,
                    step: 1.0,
                    unit: "%".to_string(),
                    on_change: move |margin| {
                        config.write().reading.full_screen.left_margin = normalize_full_screen_margin(margin);
                    },
                    shipped: Some(defaults.reading.full_screen.left_margin),
                }
            }

            PreferenceItem {
                label: t!("preferences.reading.full_screen.right.label").to_string(),
                description: t!("preferences.reading.full_screen.right.description").to_string(),
                control_id: "full-screen-right-margin".to_string(),
                SliderInput {
                    id: "full-screen-right-margin".to_string(),
                    label: t!("preferences.reading.full_screen.right.label").to_string(),
                    value: normalize_full_screen_margin(reading_cfg.full_screen.right_margin),
                    min: MIN_FULL_SCREEN_MARGIN,
                    max: MAX_FULL_SCREEN_MARGIN,
                    step: 1.0,
                    unit: "%".to_string(),
                    on_change: move |margin| {
                        config.write().reading.full_screen.right_margin = normalize_full_screen_margin(margin);
                    },
                    shipped: Some(defaults.reading.full_screen.right_margin),
                }
            }

            ToggleRow {
                label: t!("preferences.reading.full_screen.cursor.label").to_string(),
                description: Some(t!("preferences.reading.full_screen.cursor.description").to_string()),
                checked: reading_cfg.full_screen.auto_hide_cursor,
                on_change: move |on| config.write().reading.full_screen.auto_hide_cursor = on,
                shipped: Some(defaults.reading.full_screen.auto_hide_cursor),
            }

            if reading_cfg.full_screen.auto_hide_cursor {
                PreferenceItem {
                    label: t!("preferences.reading.full_screen.cursor_delay.label").to_string(),
                    control_id: "full-screen-cursor-delay".to_string(),
                    description: t!("preferences.reading.full_screen.cursor_delay.description").to_string(),
                    SliderInput {
                        id: "full-screen-cursor-delay".to_string(),
                        label: t!("preferences.reading.full_screen.cursor_delay.label").to_string(),
                        value: reading_cfg.full_screen.cursor_hide_delay_seconds.clamp(1, 10) as f64,
                        min: 1.0,
                        max: 10.0,
                        step: 1.0,
                        unit: "s".to_string(),
                        on_change: move |seconds: f64| {
                            config.write().reading.full_screen.cursor_hide_delay_seconds = seconds.round().clamp(1.0, 10.0) as u32;
                        },
                        shipped: Some(defaults.reading.full_screen.cursor_hide_delay_seconds as f64),
                    }
                }
            }

            ChoiceRow {
                name: "full-screen-max-heading-level".to_string(),
                label: t!("preferences.reading.full_screen.heading_level.label").to_string(),
                description: Some(t!("preferences.reading.full_screen.heading_level.description").to_string()),
                options: (1_u32..=6)
                    .map(|level| ChoiceItem { value: level, label: format!("H{level}") })
                    .collect(),
                selected: reading_cfg.full_screen.contents_max_heading_level(true),
                on_change: move |level: u32| {
                    config.write().reading.full_screen.max_heading_level = level.clamp(1, 6);
                },
                shipped: Some(defaults.reading.full_screen.max_heading_level),
            }

            h3 { class: "preference-section-title", {t!("preferences.reading.typography.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.reading.typography.measure.label").to_string(),
                description: t!("preferences.reading.typography.measure.description", hint = measure_hint(typography_cfg.measure)).to_string(),
                SliderInput {
                    value: typography_cfg.measure,
                    min: MIN_MEASURE,
                    max: MAX_MEASURE,
                    step: 1.0,
                    unit: "em".to_string(),
                    on_change: move |measure| {
                        config.write().typography.measure = normalize_measure(measure);
                    },
                    shipped: Some(defaults.typography.measure),
                }
            }

            ChoiceRow {
                name: "reading-measure-preset".to_string(),
                label: t!("preferences.reading.typography.presets.label").to_string(),
                description: None,
                options: measure_presets()
                    .into_iter()
                    .map(|(label, measure)| ChoiceItem { value: measure, label })
                    .collect(),
                selected: typography_cfg.measure,
                on_change: move |measure| {
                    config.write().typography.measure = measure;
                },
            }

            PreferenceItem {
                label: t!("preferences.reading.typography.line_height.label").to_string(),
                description: t!("preferences.reading.typography.line_height.description").to_string(),
                SliderInput {
                    value: typography_cfg.line_height,
                    min: MIN_LINE_HEIGHT,
                    max: MAX_LINE_HEIGHT,
                    step: LINE_HEIGHT_STEP,
                    unit: String::new(),
                    decimals: 2,
                    on_change: move |line_height| {
                        config.write().typography.line_height = normalize_line_height(line_height);
                    },
                    shipped: Some(defaults.typography.line_height),
                }
            }

            PreferenceItem {
                label: t!("preferences.reading.typography.font_family.label").to_string(),
                description: t!("preferences.reading.typography.font_family.description").to_string(),
                OptionCards {
                    name: "reading-font-family".to_string(),
                    options: vec![
                        OptionCardItem {
                            icon: None,
                            value: FontFamilyChoice::Sans,
                            title: t!("preferences.reading.typography.font_family.sans.title").to_string(),
                            description: Some(t!("preferences.reading.typography.font_family.sans.description").to_string()),
                        },
                        OptionCardItem {
                            icon: None,
                            value: FontFamilyChoice::Serif,
                            title: t!("preferences.reading.typography.font_family.serif.title").to_string(),
                            description: Some(t!("preferences.reading.typography.font_family.serif.description").to_string()),
                        },
                        OptionCardItem {
                            icon: None,
                            value: FontFamilyChoice::Mono,
                            title: t!("preferences.reading.typography.font_family.mono.title").to_string(),
                            description: Some(t!("preferences.reading.typography.font_family.mono.description").to_string()),
                        },
                        OptionCardItem {
                            icon: None,
                            value: FontFamilyChoice::Custom,
                            title: t!("preferences.reading.typography.font_family.custom.title").to_string(),
                            description: Some(t!("preferences.reading.typography.font_family.custom.description").to_string()),
                        },
                    ],
                    selected: typography_cfg.font_family,
                    on_change: move |font_family| {
                        config.write().typography.font_family = font_family;
                    },
                    shipped: Some(defaults.typography.font_family),
                }
                if typography_cfg.font_family == FontFamilyChoice::Custom {
                    div {
                        class: "typography-custom-font",
                        input {
                            r#type: "text",
                            spellcheck: false,
                            placeholder: "\"Georgia\", serif",
                            value: "{typography_cfg.custom_font_family}",
                            oninput: move |event| {
                                config.write().typography.custom_font_family = event.value();
                            },
                        }
                        if typography_cfg.font_stack().is_none() {
                            p {
                                class: "preference-description",
                                {t!("preferences.reading.typography.font_family.invalid").to_string()}
                            }
                        }
                    }
                }
            }

            PreferenceItem {
                label: t!("preferences.reading.typography.font_size.label").to_string(),
                description: t!("preferences.reading.typography.font_size.description").to_string(),
                SliderInput {
                    value: typography_cfg.font_size,
                    min: MIN_FONT_SIZE,
                    max: MAX_FONT_SIZE,
                    step: 1.0,
                    unit: "px".to_string(),
                    on_change: move |font_size| {
                        config.write().typography.font_size = normalize_font_size(font_size);
                    },
                    shipped: Some(defaults.typography.font_size),
                }
            }


            div {
                class: "typography-sample",
                style: "{typography_cfg.css_declarations()}",
                div {
                    class: "markdown-body",
                    p { lang: "en", "{SAMPLE_LATIN}" }

                }
            }

            h3 { class: "preference-section-title", {t!("preferences.reading.trace.title").to_string()} }

            PreferenceItem {
                label: t!("preferences.reading.trace.when.label").to_string(),
                description: t!("preferences.reading.trace.when.description").to_string(),
                OptionCards {
                    name: "reading-recent-trace".to_string(),
                    options: vec![
                        OptionCardItem {
                            icon: None,
                            value: RecentTrace::Never,
                            title: t!("preferences.reading.trace.when.never.title").to_string(),
                            description: Some(t!("preferences.reading.trace.when.never.description").to_string()),
                        },
                        OptionCardItem {
                            icon: None,
                            value: RecentTrace::HiddenWhenSidebar,
                            title: t!("preferences.reading.trace.when.not_with_panel.title").to_string(),
                            description: Some(t!("preferences.reading.trace.when.not_with_panel.description").to_string()),
                        },
                        OptionCardItem {
                            icon: None,
                            value: RecentTrace::Always,
                            title: t!("preferences.reading.trace.when.always.title").to_string(),
                            description: Some(t!("preferences.reading.trace.when.always.description").to_string()),
                        },
                    ],
                    selected: sidebar_cfg.recent_trace,
                    on_change: move |new_trace| {
                        config.write().sidebar.recent_trace = new_trace;
                    },
                    shipped: Some(defaults.sidebar.recent_trace),
                }
            }

            PreferenceItem {
                label: t!("preferences.reading.trace.count.label").to_string(),
                description: t!("preferences.reading.trace.count.description").to_string(),
                SliderInput {
                    value: sidebar_cfg.recent_trace_count as f64,
                    min: 1.0,
                    max: 12.0,
                    step: 1.0,
                    unit: String::new(),
                    on_change: move |new_count: f64| {
                        config.write().sidebar.recent_trace_count = new_count.max(1.0) as usize;
                    },
                    shipped: Some(defaults.sidebar.recent_trace_count as f64),
                }
            }

            h3 { class: "preference-section-title", {t!("preferences.reading.reading_time.title").to_string()} }

            ToggleRow {
                label: t!("preferences.reading.reading_time.show.label").to_string(),
                description: Some(t!("preferences.reading.reading_time.show.description").to_string()),
                checked: reading_cfg.show_time,
                on_change: move |on| config.write().reading.show_time = on,
                shipped: Some(defaults.reading.show_time),
            }

            PreferenceItem {
                label: t!("preferences.reading.reading_time.words_per_minute.label").to_string(),
                description: t!("preferences.reading.reading_time.words_per_minute.description").to_string(),
                SliderInput {
                    value: reading_cfg.words_per_minute as f64,
                    min: 100.0,
                    max: 600.0,
                    step: 10.0,
                    unit: String::new(),
                    on_change: move |speed: f64| {
                        config.write().reading.words_per_minute = speed.max(1.0) as u32;
                    },
                    shipped: Some(defaults.reading.words_per_minute as f64),
                }
            }


            PreferenceItem {
                label: t!("preferences.reading.reading_time.min_minutes.label").to_string(),
                description: t!("preferences.reading.reading_time.min_minutes.description").to_string(),
                SliderInput {
                    value: reading_cfg.min_minutes as f64,
                    min: 0.0,
                    max: 30.0,
                    step: 1.0,
                    unit: t!("preferences.reading.reading_time.min_minutes.unit").to_string(),
                    on_change: move |minutes: f64| {
                        config.write().reading.min_minutes = minutes.max(0.0) as u32;
                    },
                    shipped: Some(defaults.reading.min_minutes as f64),
                }
            }

        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_measure_is_told_in_english_characters() {
        assert_eq!(measure_hint(60.0), "About 120 characters per line");
    }

    #[test]
    fn the_measure_hint_names_the_length_the_page_will_use() {
        assert_eq!(measure_hint(500.0), "About 200 characters per line");
    }
}
