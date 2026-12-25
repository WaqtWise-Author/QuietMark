//! Files: picking one to open, following a link, and revealing the document.

use super::*;
use crate::document_link::{open_document_link, LinkOpen};

pub(super) fn open_picked_file(state: &mut AppState) {
    if let Some(file) = pick_markdown_file() {
        state.open_file(file);
    }
}

pub(super) fn reveal_current_in_finder(state: &AppState) {
    if let Some(file) = get_current_file(state) {
        crate::utils::file_operations::reveal_in_finder(&file);
    }
}

fn pick_markdown_file() -> Option<std::path::PathBuf> {
    use rfd::FileDialog;
    FileDialog::new()
        .add_filter("Markdown", crate::utils::file::MARKDOWN_EXTENSIONS)
        .set_directory(std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("/")))
        .pick_file()
}

/// Open `href`, a link in the document on screen as it was written there.
pub(crate) fn open_link(state: &mut AppState, href: &str, in_new_window: bool) {
    let outside = ["http:", "https:", "mailto:", "tel:"];
    if href
        .split_inclusive(':')
        .next()
        .is_some_and(|scheme| outside.iter().any(|it| it.eq_ignore_ascii_case(scheme)))
    {
        if let Err(error) = open::that(href) {
            tracing::warn!(%error, "Failed to open a link outside the app");
        }
        return;
    }
    let Some(current_file) = get_current_file(state) else {
        return;
    };
    let how = if in_new_window {
        LinkOpen::NewWindow
    } else {
        LinkOpen::Here {
            scroll_anchor: *state.current_scroll_anchor.peek(),
        }
    };
    open_document_link(state, &current_file, href, how);
}
