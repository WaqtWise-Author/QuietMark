//! What a listed document can be done to, without opening it.

use crate::text::t;
use dioxus::prelude::*;
use std::path::PathBuf;

use crate::components::icon::{Icon, IconName};
use crate::state::AppState;

/// What a listed document can be done to, without opening it.
///
/// Drawn only under the pointer — a row at rest is a name — and standing where
/// the clock was, so the row is the same width either way.
///
/// A place's bin comes last, at the row's own edge. It is the one of them that
/// is also drawn at rest, so it is the one that has to stay where it is when
/// the others arrive; put first, it would jump left the moment the pointer
/// touched the row.
#[component]
pub fn RowActions(
    path: PathBuf,
    /// Whether this row can be forgotten.
    ///
    /// Forgetting drops a document from the reading history, so it is offered
    /// on rows that *are* history.
    #[props(default = false)]
    forgettable: bool,
    /// Whether this row is a folder, which can be made the one this window is
    /// in. A document cannot: it is read, not stood in.
    #[props(default = false)]
    rootable: bool,
    /// Whether this row is a root, which is the only kind of row with a folder
    /// *above* it that is not already drawn: everything under a root is in the
    /// tree, and the way out of the top of it is this.
    #[props(default = false)]
    root: bool,
    /// Whether this root is one of the places, rather than the folder this
    /// window is in. Going up moves whichever of the two the row belongs to,
    /// and a place is the one that can be taken off its list.
    #[props(default = false)]
    place: bool,
) -> Element {
    let mut state = use_context::<AppState>();
    let mut copied = use_signal(|| false);

    rsx! {
        div {
            class: "left-sidebar-row-actions",

            // Going up moves the row, not some other row: a place becomes its
            // parent and keeps its position on the list, and the window's own
            // folder becomes its parent. A single arrow that changed the group
            // below the one it was drawn in left the row it was pressed on
            // sitting exactly where it was.
            if root && path.parent().is_some() {
                button {
                    class: "left-sidebar-row-action",
                    "data-qm-tooltip": if place { t!("sidebar.row_actions.move_place_up").to_string() } else { t!("sidebar.row_actions.go_up").to_string() },
                    onclick: {
                        let path = path.clone();
                        move |evt: Event<MouseData>| {
                            evt.stop_propagation();
                            state.move_root_up(&path, place);
                        }
                    },
                    Icon { name: IconName::FolderUp, size: 16 }
                }
            }

            if rootable {
                button {
                    class: "left-sidebar-row-action",
                    title: t!("sidebar.row_actions.make_root").to_string(),
                    onclick: {
                        let path = path.clone();
                        move |evt: Event<MouseData>| {
                            evt.stop_propagation();
                            state.add_root(&path);
                        }
                    },
                    Icon { name: IconName::FolderOpen, size: 16 }
                }
            }

            button {
                class: "left-sidebar-row-action",
                class: if copied() { "copied" },
                title: t!("sidebar.row_actions.copy_path").to_string(),
                onclick: {
                    let path = path.clone();
                    move |evt: Event<MouseData>| {
                        evt.stop_propagation();
                        crate::utils::clipboard::copy_text(path.to_string_lossy());
                        copied.set(true);
                        spawn(async move {
                            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                            copied.set(false);
                        });
                    }
                },
                Icon {
                    name: if copied() { IconName::Check } else { IconName::Copy },
                    size: 16,
                }
            }

            // Nothing is lost by forgetting a row — reading the document
            // again brings it back — so it is no louder than the rest.
            if forgettable {
                button {
                    class: "left-sidebar-row-action",
                    title: t!("sidebar.row_actions.forget").to_string(),
                    onclick: {
                        let path = path.clone();
                        move |evt: Event<MouseData>| {
                            evt.stop_propagation();
                            crate::visits::forget_visit(&path);
                        }
                    },
                    Icon { name: IconName::Trash, size: 16 }
                }
            }

            if place {
                button {
                    class: "left-sidebar-row-action left-sidebar-row-action-shown",
                    title: t!("sidebar.row_actions.remove_from_places").to_string(),
                    onclick: {
                        let path = path.clone();
                        move |evt: Event<MouseData>| {
                            evt.stop_propagation();
                            crate::bookmarks::remove_place(&path);
                        }
                    },
                    Icon { name: IconName::Trash, size: 16 }
                }
            }
        }
    }
}
