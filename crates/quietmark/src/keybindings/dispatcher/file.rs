//! Files: picking one to open, following a link, and revealing the document.

use dioxus::document;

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

pub(super) fn open_link_from_cursor(state: &mut AppState, open_in_new_window: bool) {
    let Some(current_file) = get_current_file(state) else {
        return;
    };
    let mut app_state = *state;

    spawn_detached(async move {
        let js =
            "(() => { const href = window.QuietMark?.contentCursor?.getLinkHref?.() ?? ''; dioxus.send(href); })()";
        let mut eval = document::eval(js);
        let Ok(href) = eval.recv::<String>().await else {
            return;
        };
        if href.is_empty() {
            return;
        }

        if href.starts_with("http://") || href.starts_with("https://") {
            let _ = open::that(href);
            return;
        }

        let how = if open_in_new_window {
            LinkOpen::NewWindow
        } else {
            LinkOpen::Here {
                scroll_anchor: *app_state.current_scroll_anchor.read(),
            }
        };
        open_document_link(&mut app_state, &current_file, &href, how);
    });
}
