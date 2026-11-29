//! Find, in the header's own row.
//!
//! Typing previews matches without moving the document. Enter visits the first
//! result, then the next; Shift+Enter walks backwards. Pinning is an explicit
//! action, independent of navigation. Closing removes temporary search marks.

use crate::text::t;
use dioxus::document;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::keybindings::{dispatcher::dispatch_action, Action};
use crate::state::AppState;
use crate::utils::task::spawn_detached;

/// Search for what the field holds.
const JS_FIND: &str = r#"
    const input = document.querySelector('.search-input');
    if (input) window.QuietMark.search.find(input.value);
"#;

/// Empty the field and take its highlights off the page.
const JS_CLEAR: &str = r#"
    const input = document.querySelector('.search-input');
    if (input) {
        input.value = '';
        input.focus();
    }
    window.QuietMark.search.clear();
"#;

const JS_FOCUS: &str = r#"
    const input = document.querySelector('.search-input');
    if (input) {
        input.focus();
        window.QuietMark.search.find(input.value);
    }
"#;

/// An old field's teardown must not clear a newly opened Find after a tab switch.
const JS_CLOSE: &str = r#"
    if (!document.querySelector('.search-input')) {
        window.QuietMark.search.clear();
        document.body.focus();
    }
"#;

/// The field, drawn only while the search is on.
#[component]
pub fn HeaderFind() -> Element {
    let mut state = use_context::<AppState>();
    let match_count = *state.search_match_count.read();
    let current_index = *state.search_current_index.read();
    let has_query = state
        .search_query
        .read()
        .as_ref()
        .is_some_and(|q| !q.is_empty());

    // Opening is what mounts this, so this is where the focus goes — and
    // `search_focus_request` is bumped on every request, so pressing the
    // shortcut again with the field already open refocuses it.
    use_effect(move || {
        let _ = state.search_focus_request.read();
        let initial_text = state.search_initial_text.read().clone();
        let js = match initial_text.as_deref().filter(|text| !text.is_empty()) {
            Some(text) => format!(
                r#"
                const input = document.querySelector('.search-input');
                if (input) {{
                    input.value = {};
                    input.focus();
                    input.select();
                    window.QuietMark.search.find(input.value);
                }}
                "#,
                serde_json::to_string(text).unwrap_or_default()
            ),
            None => JS_FOCUS.to_string(),
        };
        if initial_text.is_some() {
            state.search_initial_text.set(None);
        }
        spawn(async move {
            let _ = document::eval(&js).await;
        });
    });

    // Teardown belongs to the window so it survives this component unmounting.
    use_drop(move || {
        spawn_detached(async move {
            let _ = document::eval(JS_CLOSE).await;
        });
    });

    rsx! {
        div {
            class: "header-find",

            div {
                class: "header-find-field",

                Icon { name: IconName::Search }

                // Uncontrolled, so an input method's composition is left alone.
                input {
                    r#type: "text",
                    class: "search-input",
                    placeholder: t!("find.placeholder").to_string(),
                    "aria-label": t!("find.placeholder").to_string(),
                    autocorrect: "off",
                    autocapitalize: "off",
                    spellcheck: "false",
                    "aria-describedby": "find-status",
                    oninput: move |_| {
                        spawn(async move {
                            let _ = document::eval(JS_FIND).await;
                        });
                    },
                }

                button {
                    class: "field-clear search-clear",
                    r#type: "button",
                    title: t!("find.clear").to_string(),
                    "aria-label": t!("find.clear").to_string(),
                    onclick: move |_| {
                        spawn(async move {
                            let _ = document::eval(JS_CLEAR).await;
                        });
                    },
                    Icon { name: IconName::Close, size: 12 }
                }

                span {
                    id: "find-status",
                    class: "header-find-count",
                    role: "status",
                    "aria-live": "polite",
                    "aria-atomic": "true",
                    if has_query {
                        if match_count > 0 {
                            "{current_index} / {match_count}"
                        } else {
                            {t!("find.no_results").to_string()}
                        }
                    }
                }
            }

            button {
                r#type: "button",
                class: "nav-button search-previous",
                title: t!("find.previous").to_string(),
                "aria-label": t!("find.previous").to_string(),
                disabled: match_count == 0,
                onclick: move |_| dispatch_action(&Action::SearchPrev, state),
                Icon { name: IconName::ChevronUp }
            }
            button {
                r#type: "button",
                class: "nav-button search-next",
                title: t!("find.next").to_string(),
                "aria-label": t!("find.next").to_string(),
                disabled: match_count == 0,
                onclick: move |_| dispatch_action(&Action::SearchNext, state),
                Icon { name: IconName::ChevronDown }
            }
            button {
                r#type: "button",
                class: "nav-button search-pin",
                title: t!("find.pin").to_string(),
                "aria-label": t!("find.pin").to_string(),
                disabled: !has_query,
                onclick: move |_| dispatch_action(&Action::SearchPinCurrent, state),
                Icon { name: IconName::Pin }
            }
            button {
                r#type: "button",
                class: "nav-button",
                title: t!("find.close").to_string(),
                "aria-label": t!("find.close").to_string(),
                onclick: move |_| state.close_search(),
                Icon { name: IconName::Close }
            }
        }
    }
}
