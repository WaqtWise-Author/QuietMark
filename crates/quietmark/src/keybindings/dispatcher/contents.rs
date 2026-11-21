//! Moving through the contents while they are held open.
//!
//! The list is the gutter's own — the same headings, in the same place — so
//! these keys move a cursor through what is already on screen rather than
//! opening a second list of their own.

use super::*;
use crate::markdown::HeadingInfo;

/// Move the cursor by one heading, from wherever it is.
pub(super) fn step_contents(state: &mut AppState, forward: bool) {
    let headings = state.contents_headings();
    let next = step_heading(&headings, state.contents_cursor.read().as_deref(), forward);
    let has_next = next.is_some();
    state.contents_cursor.set(next);
    if !has_next {
        return;
    }
    scroll_into_view(".contents-toc-row.keyboard-focused");
}

/// Resolve by stable heading ID so a change in depth cannot shift the cursor
/// onto a different row. An excluded ID starts a fresh traversal.
fn step_heading(headings: &[HeadingInfo], current: Option<&str>, forward: bool) -> Option<String> {
    let at = current.and_then(|id| headings.iter().position(|heading| heading.id == id));
    step(at, headings.len(), forward).map(|index| headings[index].id.clone())
}

/// Where one step lands, or `None` when there is nothing to step through.
///
/// From nowhere it starts at the end it is walking from: the first step down
/// lands on the first heading, the first step up on the last. Both ends stop
/// rather than wrap — this list is the document's shape, and a cursor that
/// reappeared at the top of it would lose where the reader was in it. (The
/// palette wraps, because there the list is short and its order is not the
/// document's.)
fn step(at: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    Some(match (at, forward) {
        (None, true) => 0,
        (None, false) => last,
        (Some(at), true) => (at + 1).min(last),
        (Some(at), false) => at.saturating_sub(1),
    })
}

/// Go to the heading the cursor is on, and let the list go.
///
/// The list was opened to get somewhere; once it has, keeping it over the
/// page would leave the reader looking at the map instead of the place.
pub(super) fn confirm_contents(state: &mut AppState) {
    let Some(id) = state.contents_cursor.read().clone() else {
        return;
    };
    // A previously focused row may have been excluded by a depth change.
    if !state
        .contents_headings()
        .iter()
        .any(|heading| heading.id == id)
    {
        state.contents_cursor.set(None);
        return;
    }
    if !*state.distraction_free_full_screen.peek() {
        state.close_contents();
    }
    spawn_detached(async move {
        let _ = document::eval(&crate::document_link::scroll_to_heading_js(&id)).await;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_first_step_starts_at_the_end_it_is_walking_from() {
        assert_eq!(step(None, 4, true), Some(0));
        assert_eq!(step(None, 4, false), Some(3));
    }

    #[test]
    fn both_ends_stop_rather_than_wrap() {
        assert_eq!(step(Some(3), 4, true), Some(3));
        assert_eq!(step(Some(0), 4, false), Some(0));
    }

    #[test]
    fn keyboard_walk_uses_visible_ids_and_handles_an_excluded_cursor() {
        let headings: Vec<_> = [(1, "chapter"), (2, "section"), (1, "next")]
            .into_iter()
            .map(|(level, id)| HeadingInfo {
                level,
                id: id.to_string(),
                text: id.to_string(),
            })
            .collect();
        assert_eq!(
            step_heading(&headings, Some("section"), true).as_deref(),
            Some("next")
        );
        assert_eq!(
            step_heading(&headings, Some("hidden"), true).as_deref(),
            Some("chapter")
        );
        assert_eq!(
            step_heading(&headings, Some("hidden"), false).as_deref(),
            Some("next")
        );
        assert_eq!(step_heading(&[], Some("hidden"), true), None);
    }

    #[test]
    fn a_document_with_no_headings_has_nowhere_to_step() {
        assert_eq!(step(None, 0, true), None);
        assert_eq!(step(Some(0), 0, false), None);
    }
}
