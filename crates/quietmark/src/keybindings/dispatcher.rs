use dioxus::document;
use dioxus::prelude::*;

use crate::pinned_search::add_pinned_search;
use crate::state::AppState;
use crate::utils::task::spawn_detached;

use super::Action;

mod clipboard;
mod file;
mod highlight;
mod reveal;
mod search;
mod window;

use clipboard::*;
use file::*;
use reveal::*;
use search::*;
use window::*;

// What the rest of the app reaches for by name, which is what the menus and
// the content's own context menu need.
pub(crate) use clipboard::{copy_image_from_src, copy_rasterized_image};

pub(crate) use highlight::highlight_selection;
pub(crate) use reveal::content_cursor_eval;

/// Do what `action` asks for.
///
/// `Cancel` is the exception: it is answered where the keys are heard, in
/// `components::app::keyboard`, because what it puts away is the window's.
///
/// Actions are dispatched from menu items as well as from the keyboard, and
/// a menu closes as part of the click that picks an item. Everything async
/// here is therefore spawned with [`spawn_detached`], so an action outlives
/// the widget that asked for it.
pub fn dispatch_action(action: &Action, mut state: AppState) {
    match action {
        Action::ScrollDown => scroll_eval("down"),
        Action::ScrollUp => scroll_eval("up"),
        Action::ScrollPageDown => scroll_eval("pageDown"),
        Action::ScrollPageUp => scroll_eval("pageUp"),
        Action::ScrollTop => scroll_eval("toTop"),
        Action::ScrollBottom => scroll_eval("toBottom"),

        Action::HistoryBack => {
            state.save_scroll_and_go_back();
        }
        Action::HistoryForward => {
            state.save_scroll_and_go_forward();
        }

        Action::SearchOpen => search_open(&mut state),
        Action::SearchNext => search_navigate_eval("next"),
        Action::SearchPrev => search_navigate_eval("prev"),
        Action::SearchClear => state.close_search(),
        Action::SearchPinCurrent => search_pin_current(&mut state),

        Action::CopyFilePath => copy_current_file_path(&state),
        Action::CopyDocumentContent => copy_document_content(&state),

        Action::WindowDuplicate => duplicate_window(&mut state),
        Action::WindowReload => state.reload_document(),
        Action::WindowToggleDistractionFreeFullScreen => {
            state.toggle_distraction_free_full_screen()
        }

        Action::TabNext => state.step_tab(1),
        Action::TabPrevious => state.step_tab(-1),

        Action::FileOpen => open_picked_file(&mut state),
        Action::FileOpenLink => open_link_from_cursor(&mut state, false),
        Action::FileOpenLinkInNewWindow => open_link_from_cursor(&mut state, true),
        Action::FileSaveImageAs => save_image_from_cursor(),
        Action::FileRevealInFinder => reveal_current_in_finder(&state),
        Action::FilePrint => crate::utils::print::print_window(),

        Action::Cancel => {}
    }
}

pub(crate) fn show_action_feedback(message: &str) {
    let msg = serde_json::to_string(message).unwrap_or_else(|_| "\"Done\"".to_string());
    let js = format!("window.QuietMark?.feedback?.show?.({msg});");
    spawn_detached(async move {
        let _ = document::eval(&js).await;
    });
}

fn get_current_file(state: &AppState) -> Option<std::path::PathBuf> {
    match &state.document.read().content {
        crate::state::DocumentContent::File(path) => Some(path.clone()),
        _ => None,
    }
}
