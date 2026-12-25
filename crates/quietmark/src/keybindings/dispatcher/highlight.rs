//! Highlighting the selection.
//!
//! The page names what is selected (`frontend/src/user-highlights.ts`);
//! what is kept is `crate::highlights`, which tells every window showing
//! the document to draw it again.

use crate::text::t;
use dioxus::document;

use super::*;
use crate::highlights::page::doc_name;
use crate::highlights::{HighlightColor, TextAnchor};

/// A place the page says is selected, in the document it has drawn.
#[derive(serde::Deserialize)]
struct Selected {
    doc: Option<String>,
    anchor: TextAnchor,
}

/// Highlight the selection in `color`.
///
/// Picking the menu's item may already have taken the selection away, so the
/// one the menu opened on stands in for it.
pub(crate) fn highlight_selection(state: &AppState, color: HighlightColor) {
    // Plain text is one code block, and a code block is not marked.
    if state.rendered_source.peek().is_none() {
        return;
    }
    let Some(file) = state.current_file() else {
        return;
    };
    spawn_detached(async move {
        let js = "dioxus.send(window.QuietMark?.highlights?.describeMenuSelection?.() ?? null)";
        match document::eval(js).recv::<Option<Selected>>().await {
            // Taken from a page still showing the document before this one:
            // its words belong there, not here.
            Ok(Some(selected)) if selected.doc.as_deref() != Some(doc_name(&file).as_str()) => {
                tracing::debug!("The selection was made in a document no longer shown");
            }
            Ok(Some(Selected { anchor, .. })) => {
                if crate::highlights::add(&file, anchor, color).is_none() {
                    show_action_feedback(&t!("keybindings.feedback.highlight_not_kept"));
                    return;
                }
                // The highlight is what shows the words were taken; a
                // selection left over them would hide it.
                let _ = document::eval("window.getSelection()?.removeAllRanges();").await;
            }
            Ok(None) => show_action_feedback(&t!("keybindings.feedback.select_text_to_highlight")),
            Err(error) => tracing::debug!(%error, "The selection was not described"),
        }
    });
}
