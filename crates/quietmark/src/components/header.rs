mod breadcrumb_menu;

use crate::text::t;
use dioxus::prelude::*;

use crate::components::app_menu::AppMenu;
use crate::components::find::HeaderFind;
use crate::components::header::breadcrumb_menu::Breadcrumb;
use crate::components::icon::{Icon, IconName};
use crate::components::reading_time::ReadingTime;
use crate::components::theme_selector::ThemeSelector;
use crate::state::AppState;

#[component]
pub fn Header() -> Element {
    let mut state = use_context::<AppState>();

    let mut is_menu_open = use_signal(|| false);

    let document = state.document();
    let file = document.display_name();
    // A search takes the breadcrumb's room rather than a row of its own: one
    // row is all it needs once the pinned marks live in the contents, and a
    // row of its own is a row over the top of the document.
    let finding = *state.search_open.read();
    // Both of the right-hand controls act on a document: one searches it, the
    // other enters Full Screen. With no document they can do neither,
    // and a control that cannot act is not drawn.
    let reading = !document.is_empty();

    let menu_here = !state.visible_chrome().rail;

    use_effect(move || {
        if state.visible_chrome().rail || *state.distraction_free_full_screen.read() {
            is_menu_open.set(false);
        }
    });

    let is_reloading = use_signal(|| false);
    let mut is_reloading_write = is_reloading;

    let on_reload = move |_| {
        // Set reloading state
        is_reloading_write.set(true);

        state.reload_document();

        // Reset reloading state after animation
        spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(600)).await;
            is_reloading_write.set(false);
        });
    };

    rsx! {
        div {
            class: "header",

            // File name display (left side) with navigation buttons
            div {
                class: "header-left",

                // The rail carries the menu; a window too narrow for a rail
                // has it here.
                if menu_here {
                    button {
                        class: "nav-button app-menu-button",
                        class: if *is_menu_open.read() { "active" },
                        // No tooltip: the menu opens directly under this glyph,
                        // and the note would land on its first item.
                        "aria-label": t!("header.menu").to_string(),
                        "aria-haspopup": "menu",
                        "aria-expanded": *is_menu_open.read(),
                        onclick: move |_| is_menu_open.toggle(),
                        Icon { name: IconName::Menu2, size: 21 }
                    }
                }

                if finding {
                    HeaderFind {}
                }

                // The name of what is being read is also the way back to
                // what was read before it.
                if !finding {
                    Breadcrumb { label: file }
                }

                div {
                    class: "file-action-buttons",
                    hidden: finding,

                    // Shown on hover.
                    if document.file().is_some() {
                        button {
                            class: "nav-button copy-document-button",
                            title: t!("header.copy_document_content").to_string(),
                            "aria-label": t!("header.copy_document_content").to_string(),
                            disabled: state.document.read().is_empty(),
                            onclick: move |_| {
                                crate::keybindings::dispatcher::dispatch_action(&crate::keybindings::Action::CopyDocumentContent, state);
                            },
                            Icon { name: IconName::File }
                        }

                        button {
                            class: "nav-button reload-button",
                            class: if *is_reloading.read() { "reloading" },
                            onclick: on_reload,
                            title: t!("header.reload_file").to_string(),
                            Icon { name: IconName::Refresh }
                        }
                    }
                }
            }

            // Right side controls
            div {
                class: "header-right",

                if reading {
                ReadingTime {}


                // Search button
                button {
                    class: "nav-button search-button",
                    class: if *state.search_open.read() { "active" },
                    title: t!("header.search_in_page").to_string(),
                    // The field focuses itself as it mounts.
                    onclick: move |_| state.toggle_search(),
                    Icon { name: IconName::Search, size: 21 }
                }

                button {
                    class: "nav-button distraction-free-button",
                    title: t!("header.distraction_free_full_screen").to_string(),
                    "aria-label": t!("header.distraction_free_full_screen").to_string(),
                    onclick: move |_| state.toggle_distraction_free_full_screen(),
                    Icon { name: IconName::Maximize, size: 21 }
                }

                }

                // Theme selector
                ThemeSelector { current_theme: state.current_theme }
            }

            if menu_here && *is_menu_open.read() {
                AppMenu {
                    on_close: move |_| is_menu_open.set(false),
                }
            }

        }
    }
}
