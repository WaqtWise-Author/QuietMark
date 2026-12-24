use crate::text::t;
use dioxus::document;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::components::pinned_marks::PinnedMarks;
use crate::components::user_highlights::UserHighlights;
use crate::document_link::scroll_to_heading_js;
use crate::markdown::HeadingInfo;
use crate::pinned_search::{PinnedSearch, PINNED_SEARCHES};
use crate::state::AppState;

/// How many headings the line can carry a number and a full dot for each of.
const DENSE_AT: usize = 24;

/// The number an author wrote at the head of a heading — `4.5` in
/// "4.5 Comments that repeat the code" — and the name after it.
///
/// Only a number followed by more text counts: "2024" alone is a name, and
/// "3D shapes" does not start with a number of its own.
fn section_number(text: &str) -> Option<(&str, &str)> {
    let text = text.trim();
    let (head, name) = text.split_once(char::is_whitespace)?;
    let number = head.trim_end_matches(['.', ')', ':']);
    let numbered = !number.is_empty()
        && number.len() <= 8
        && number
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()));
    let name = name.trim_start();
    (numbered && !name.is_empty()).then_some((number, name))
}

/// The contents, as one line down the page's right edge — and the names its
/// sections stand for, for as long as the pointer is on it.
///
/// A panel of headings was a second thing to open, close and mis-open; a line
/// beside the text is always there, and what it costs the page is a column of
/// margin (`layout_budget::GUTTER_WIDTH`). Each heading is a dot on it, in
/// order; the line is filled as far as the section being read, whose dot is
/// the large one, so how far along the reader is needs no word being read.
///
/// Resting on it brings the names out over the document. It is the rail's
/// rule applied to the other edge: the strip is visible, it exists to be aimed
/// at, and what it opens floats rather than pushing the text aside, so opening
/// it by accident costs nothing. The dots stay where they are while it is out
/// — they are what a pinned search will colour, and a list that replaced them
/// would take those marks away with it.
///
/// The marks a search pinned are listed here too, above the headings. Their
/// colour is already on these dots; listing them anywhere else would put the
/// mark and the way to change it in two places, and the way to change it in a
/// bar that closes.
///
/// The reader's highlights follow them for the same reason: their colour is on
/// the dots too.
///
/// Asked for by name (`contents.toggle`), the same list is held open instead
/// of following the pointer, and the keyboard walks it. It is one list either
/// way: a second panel drawn somewhere else would be a second thing to learn
/// for the same headings — and at a width that has folded the line away, the
/// list asked for by name is the only way to them, so it is drawn without the
/// line beside it.
///
/// Full screen is for the document alone, so there the line stays out of
/// sight until the pointer comes to that edge. A press anywhere along it
/// holds this same list open until an outside press or full-screen exit.
#[component]
pub fn ContentsGutter(
    headings: Vec<HeadingInfo>,
    /// Whether the ruler is drawn beside the document. A narrow window folds
    /// it away; the list can still be asked for.
    ruler: bool,
) -> Element {
    let state = use_context::<AppState>();
    let mut pinned = use_signal(|| PINNED_SEARCHES.read().pinned_searches.clone());

    use_future(move || async move {
        let mut rx = PINNED_SEARCHES.subscribe();
        while rx.recv().await.is_ok() {
            pinned.set(PINNED_SEARCHES.read().pinned_searches.clone());
        }
    });

    let marks = pinned.read().clone();
    let open = *state.contents_open.read();
    let full_screen = *state.distraction_free_full_screen.read();
    let highlighted = !state.highlights.read().is_empty();
    // Nothing to rest on, and nothing to open: with neither a heading, a
    // mark — pinned or highlighted — nor a change there is no map to draw.
    // Asked for by name it still answers, so that the key does something
    // rather than nothing.
    let filtered_empty = full_screen && headings.is_empty() && !state.headings.read().is_empty();
    if headings.is_empty() && marks.is_empty() && !highlighted && !open && !filtered_empty {
        return rsx! {};
    }

    rsx! {
        if ruler {
            Ruler { headings: headings.clone(), full_screen, open, filtered_empty }
        }

        if full_screen && open {
            FullScreenContentsDismiss {}
        }

        // A sibling of the ruler, and after it: resting in the column is what
        // brings this out, and that is said in CSS as
        // `.contents-gutter:hover ~ .contents-toc-stand .contents-toc`.
        Names { headings, marks, open, filtered_empty }
    }
}

/// The document's shape, as ticks down its edge.
#[component]
fn Ruler(
    headings: Vec<HeadingInfo>,
    full_screen: bool,
    open: bool,
    filtered_empty: bool,
) -> Element {
    let mut state = use_context::<AppState>();
    rsx! {
        div {
            class: "contents-gutter",
            // Many headings leave no room for a name on each, nor for a dot
            // of full size: the line then marks chapters and lets the rest
            // be ticks.
            class: if headings.len() > DENSE_AT { "dense" },
            "aria-hidden": if !full_screen { Some("true") } else { None },

            // The ticks, in a box of their own. The column is as tall as the
            // page so that they sit level with its middle, and this is what
            // the pointer can rest in: crossing the empty part of a column is
            // crossing a margin, not reaching for the contents.
            div {
                class: "contents-gutter-run",

            if !headings.is_empty() {
                span { class: "contents-line-track" }
                span { class: "contents-line-fill" }
            }

            // With no headings there are no ticks, and a column with nothing
            // in it cannot be rested on. The marks put one thing in it.
            if headings.is_empty() {
                span {
                    class: "contents-gutter-marks",
                    Icon { name: if filtered_empty { IconName::Menu2 } else { IconName::Pin }, size: 16 }
                }
            }

            for heading in headings.iter().cloned() {
                {
                    let id = heading.id.clone();
                    let number = section_number(&heading.text).map(|(number, _)| number.to_string());
                    rsx! {
                        button {
                            key: "{heading.id}",
                            class: "contents-gutter-tick",
                            "data-level": "{heading.level}",
                            // Which heading this tick stands for, so the page
                            // can mark the one the reader is inside.
                            "data-heading": "{heading.id}",
                            // The ruler repeats what the list beside it says
                            // in words, so it is the list that answers to the
                            // keyboard and to a screen reader.
                            tabindex: "-1",
                            "aria-hidden": "true",
                            onclick: move |_| {
                                if full_screen {
                                    state.toggle_contents();
                                    return;
                                }
                                let id = id.clone();
                                spawn(async move {
                                    let _ = document::eval(&scroll_to_heading_js(&id)).await;
                                });
                            },
                            if let Some(number) = number {
                                span { class: "contents-gutter-number", "{number}" }
                            }
                            span { class: "contents-gutter-node" }
                        }
                    }
                }
            }
            if full_screen {
                button {
                    class: "contents-gutter-toggle",
                    r#type: "button",
                    "aria-label": t!("contents.label").to_string(),
                    "aria-expanded": "{open}",
                    "aria-controls": "contents-toc",
                    onclick: move |_| state.toggle_contents(),
                }
            }
            }
        }
    }
}

/// A full-screen list is held open until an outside press or full-screen exit.
#[component]
fn FullScreenContentsDismiss() -> Element {
    let mut state = use_context::<AppState>();
    crate::hooks::use_dismiss_on_outside(".contents-toc, .contents-gutter", move || {
        state.close_contents();
    });
    rsx! {}
}

/// What the ticks stand for: what changed since the document was last read,
/// the marks a search pinned, the reader's highlights, then the headings.
#[component]
fn Names(
    headings: Vec<HeadingInfo>,
    marks: Vec<PinnedSearch>,
    open: bool,
    filtered_empty: bool,
) -> Element {
    let mut state = use_context::<AppState>();
    let cursor = state.contents_cursor.read().clone();
    let nothing_marked = marks.is_empty() && state.highlights.read().is_empty();
    let full_screen = *state.distraction_free_full_screen.read();
    let filtered = full_screen && headings.len() < state.headings.read().len();

    // Normal Contents closes after a choice. Full-screen Contents stays out
    // until explicitly dismissed, even while following headings.
    let mut go_to = move |id: String| {
        if open && !full_screen {
            state.close_contents();
        }
        spawn(async move {
            let _ = document::eval(&scroll_to_heading_js(&id)).await;
        });
    };

    rsx! {
        // The band the list stands in, and the ruler's own construction
        // applied to the list: a box as tall as the extent both are measured
        // against, with the thing itself centred in it. The list is placed
        // this way rather than from the top of the page because the pointer
        // that opens it is resting on a tick, and the two have to be level
        // for it to reach the list without leaving the column — see
        // `contents-gutter.css`.
        //
        // The band is never touchable: `pointer-events` is the list's, so a
        // column of page the width of the list does not stop answering to
        // the reader because there is a band over it.
        div {
            class: "contents-toc-stand",

            nav {
                id: "contents-toc",
                class: "contents-toc",
                class: if open { "open" },
                "aria-label": t!("contents.label").to_string(),
                // A list of the interface's, though it opens over the page.
                "data-theme": crate::theme::interface_theme(*state.current_theme.read()).as_str(),
                "data-filtered-headings": if filtered { Some("true") } else { None },

                PinnedMarks { pinned_searches: marks }

                UserHighlights {}

                if !headings.is_empty() {
                    div { class: "contents-toc-label", {t!("contents.heading").to_string()} }
                }

                if filtered_empty {
                    div { class: "contents-toc-empty", {t!("contents.no_matching_headings").to_string()} }
                } else if headings.is_empty() && nothing_marked {
                    div { class: "contents-toc-empty", {t!("contents.no_headings").to_string()} }
                }

                for heading in headings.iter().cloned() {
                    {
                        let id = heading.id.clone();
                        let (number, name) = match section_number(&heading.text) {
                            Some((number, name)) => (Some(number.to_string()), name.to_string()),
                            None => (None, heading.text.clone()),
                        };
                        rsx! {
                            button {
                                key: "{heading.id}",
                                class: "contents-toc-row",
                                // Where the keys are, as opposed to where the
                                // reader is: the row marked `data-current` is
                                // the one being read, and the two are read
                                // together.
                                class: if cursor.as_deref() == Some(heading.id.as_str()) { "keyboard-focused" },
                                "data-level": "{heading.level}",
                                "data-heading": "{heading.id}",
                                onclick: move |_| go_to(id.clone()),
                                if let Some(number) = number {
                                    span { class: "contents-toc-number", "{number}" }
                                }
                                span { class: "contents-toc-name", "{name}" }
                                // One dot per mark under this heading, filled
                                // in by `reading-position.ts`: which marks
                                // those are is a question about the rendered
                                // page, which only the page can answer.
                                span { class: "contents-toc-hits" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::section_number;

    #[test]
    fn a_number_at_the_head_of_a_heading_is_its_section() {
        assert_eq!(
            section_number("4.5 Comments that repeat the code"),
            Some(("4.5", "Comments that repeat the code"))
        );
        assert_eq!(section_number("5. Summary"), Some(("5", "Summary")));
        assert_eq!(section_number("1) First"), Some(("1", "First")));
    }

    #[test]
    fn a_heading_that_only_contains_a_number_keeps_it_in_its_name() {
        for text in [
            "Summary",
            "2024",
            "3D shapes",
            "v1.2 notes",
            "1..2 odd",
            "",
            "4.5",
        ] {
            assert_eq!(section_number(text), None, "{text}");
        }
    }
}
