//! Document tabs above the reader workspace; menus use the shared popover.

mod drag;

use crate::components::context_menu::clamp_menu_position;
use crate::components::icon::{Icon, IconName};
use crate::components::popover::Popover;
use crate::state::AppState;
use crate::tabs::TabId;
use crate::text::t;
use dioxus::prelude::*;

#[component]
pub fn TabBar(hidden: bool) -> Element {
    let mut state = use_context::<AppState>();
    let tabs = state.tabs.read().clone();
    let active_document = state.document();
    let pending = state.detaching_tabs.read().clone();
    let mut menu = use_signal(|| None::<(TabId, (i32, i32))>);
    use_hook(|| {
        let script = crate::assets::main_script_url();
        document::eval(&format!(
            "import({script:?}).then(module => module.initTabDrag());"
        ));
    });
    use_effect(move || {
        let id = state.tabs.read().active;
        document::eval(&format!("document.getElementById('document-tab-{id}')?.scrollIntoView({{block:'nearest', inline:'nearest'}});"));
    });
    use_effect(use_reactive!(|hidden| {
        if hidden {
            menu.set(None);
        }
    }));
    use_effect(move || {
        if menu().is_some() {
            document::eval("document.querySelector('.tab-context-menu button')?.focus();");
        }
    });

    rsx! {
        div {
            class: "tab-bar",
            hidden,
            "aria-label": t!("tabs.open_documents").to_string(),
            div {
                class: "tab-list",
                role: "tablist",
                "aria-label": t!("tabs.open_documents").to_string(),
                for tab in tabs.items.iter() {
                    {
                        let id = tab.id;
                        let active = id == tabs.active;
                        let document = if active { &active_document } else { &tab.document };
                        let label = document.display_name();
                        let title = document.file().map(|path| path.to_string_lossy().into_owned()).unwrap_or_else(|| label.clone());
                        let transferring = pending.contains(&id);
                        rsx! {
                            div {
                                key: "{id}",
                                class: "document-tab",
                                class: if active { "active" },
                                class: if transferring { "transferring" },
                                "data-tab-id": "{id}",
                                title,
                                oncontextmenu: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let point = event.client_coordinates();
                                    let size = *state.size.peek();
                                    let position = clamp_menu_position(
                                        (point.x as i32, point.y as i32), (280, 190),
                                        (size.width as i32, size.height as i32), 8,
                                    );
                                    menu.set(Some((id, position)));
                                },
                                button {
                                    class: "tab-select",
                                    id: "document-tab-{id}",
                                    role: "tab",
                                    "aria-selected": "{active}",
                                    "aria-controls": "reader-workspace",
                                    tabindex: if active { "0" } else { "-1" },
                                    disabled: transferring,
                                    onmousedown: move |event| {
                                        if event.held_buttons().contains(dioxus::html::input_data::MouseButton::Primary) {
                                            event.prevent_default();
                                            menu.set(None);
                                            state.select_tab(id);
                                            drag::start(state, id);
                                        }
                                    },
                                    onclick: move |_| state.select_tab(id),
                                    onkeydown: move |event| {
                                        let items = state.tabs.peek();
                                        let index = items.items.iter().position(|tab| tab.id == id).unwrap_or(0);
                                        let next = match event.key() {
                                            Key::ArrowRight => Some((index + 1) % items.items.len()),
                                            Key::ArrowLeft => Some((index + items.items.len() - 1) % items.items.len()),
                                            Key::Home => Some(0),
                                            Key::End => Some(items.items.len() - 1),
                                            _ => None,
                                        };
                                        let next = next.map(|index| items.items[index].id);
                                        drop(items);
                                        if let Some(next) = next {
                                            event.prevent_default();
                                            event.stop_propagation();
                                            state.select_tab(next);
                                            document::eval(&format!("document.getElementById('document-tab-{next}')?.focus();"));
                                        }
                                    },
                                    Icon { name: IconName::File }
                                    span { class: "tab-label", "{label}" }
                                }
                                button {
                                    class: "tab-close",
                                    title: t!("tabs.close").to_string(),
                                    "aria-label": format!("{} {}", t!("tabs.close"), label),
                                    disabled: transferring,
                                    onclick: move |event| {
                                        event.stop_propagation();
                                        menu.set(None);
                                        state.close_tab(id);
                                    },
                                    Icon { name: IconName::Close, size: 12 }
                                }
                            }
                        }
                    }
                }
            }
            button {
                class: "tab-add",
                title: t!("tabs.open_file").to_string(),
                "aria-label": t!("tabs.open_file").to_string(),
                onclick: move |_| {
                    crate::keybindings::dispatcher::dispatch_action(&crate::keybindings::Action::FileOpen, state);
                },
                Icon { name: IconName::Add }
            }
        }
        if !hidden {
            if let Some((id, position)) = menu() {
                Popover {
                    backdrop_class: "context-menu-backdrop",
                    class: "context-menu tab-context-menu",
                    style: format!("left: {}px; top: {}px;", position.0, position.1),
                    role: "menu",
                    contain_clicks: true,
                    contain_dismiss: true,
                    on_close: move |_| menu.set(None),
                    div {
                    onkeydown: move |event| {
                        if event.key() == Key::Escape { event.stop_propagation(); menu.set(None); }
                    },
                    button {
                        class: "tab-menu-item", role: "menuitem",
                        disabled: pending.contains(&id),
                        onclick: move |_| { menu.set(None); state.detach_tab(id, None); },
                        Icon { name: IconName::AppWindow }
                        "{t!(\"tabs.new_window\") }"
                    }
                    div { class: "context-menu-separator", role: "separator" }
                    button {
                        class: "tab-menu-item", role: "menuitem",
                        disabled: pending.contains(&id),
                        onclick: move |_| { menu.set(None); state.close_tab(id); },
                        Icon { name: IconName::Close }
                        "{t!(\"tabs.close\") }"
                    }
                    button {
                        class: "tab-menu-item", role: "menuitem",
                        onclick: move |_| { menu.set(None); state.close_other_tabs(id); },
                        "{t!(\"tabs.close_others\") }"
                    }
                    }
                }
            }
        }
    }
}
