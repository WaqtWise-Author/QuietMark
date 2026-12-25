//! Document tabs above the reader workspace; menus use the shared popover.

mod drag;

use crate::components::context_menu::clamp_menu_position;
use crate::components::document_name::FileName;
use crate::components::icon::{Icon, IconName};
use crate::components::popover::{contain_press, Popover};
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
    let copy_numbers = tabs.copy_numbers(&active_document);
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
            document::eval(
                "document.querySelector('.tab-context-menu button:not(:disabled)')?.focus();",
            );
        }
    });

    rsx! {
        div {
            class: "tab-bar",
            hidden,
            // The tabs' own presses select and drag a tab; only what is left
            // of the bar moves the window.
            onmousedown: move |event| contain_press(&event),
            ondoubleclick: move |event| event.stop_propagation(),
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
                        let (count, number) = copy_numbers.get(&id).copied().unwrap_or((1, 1));
                        let accessible_label = if count > 1 { format!("{label} ({number})") } else { label.clone() };
                        let title = document.file().map(|path| path.to_string_lossy().into_owned()).unwrap_or_else(|| label.clone());
                        let transferring = pending.contains(&id);
                        rsx! {
                            div {
                                key: "{id}",
                                class: "document-tab",
                                class: if active { "active" },
                                class: if transferring { "transferring" },
                                "data-tab-id": "{id}",
                                oncontextmenu: move |event| {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    let point = event.client_coordinates();
                                    let size = *state.size.peek();
                                    let position = clamp_menu_position(
                                        (point.x as i32, point.y as i32), (280, 240),
                                        (size.width as i32, size.height as i32), 8,
                                    );
                                    menu.set(Some((id, position)));
                                },
                                button {
                                    class: "tab-select",
                                    "data-qm-tooltip": title,
                                    id: "document-tab-{id}",
                                    role: "tab",
                                    "aria-selected": "{active}",
                                    "aria-label": "{accessible_label}",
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
                                        if event.key() == Key::ContextMenu || (event.key() == Key::F10 && event.modifiers().shift()) {
                                            event.prevent_default();
                                            event.stop_propagation();
                                            menu.set(Some((id, (8, 44))));
                                            return;
                                        }
                                        let direction = match event.key() {
                                            Key::ArrowRight => Some((1, false)),
                                            Key::ArrowLeft => Some((-1, false)),
                                            Key::Home => Some((-1, true)),
                                            Key::End => Some((1, true)),
                                            _ => None,
                                        };
                                        let next = direction.and_then(|(direction, edge)| {
                                            state.tabs.peek().keyboard_target(id, &state.detaching_tabs.peek(), direction, edge)
                                        });
                                        if let Some(next) = next {
                                            event.prevent_default();
                                            event.stop_propagation();
                                            state.select_tab(next);
                                            document::eval(&format!("document.getElementById('document-tab-{next}')?.focus();"));
                                        }
                                    },
                                    Icon { name: IconName::File }
                                    span { class: "tab-label", FileName { name: label.clone() } }
                                    if count > 1 {
                                        span { class: "tab-copy-number", "aria-hidden": "true", "{number}" }
                                    }
                                }
                                button {
                                    class: "tab-close",
                                    title: t!("tabs.close").to_string(),
                                    "aria-label": format!("{} {}", t!("tabs.close"), accessible_label),
                                    disabled: transferring,
                                    onclick: move |event| {
                                        event.stop_propagation();
                                        menu.set(None);
                                        state.close_tab(id);
                                        focus_active_tab(state);
                                    },
                                    Icon { name: IconName::Close, size: 16 }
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
                {
                    let can_duplicate = !pending.contains(&id) && if id == tabs.active {
                        active_document.file().is_some()
                    } else {
                        tabs.get(id).is_some_and(|tab| tab.document.file().is_some())
                    };
                    rsx! { Popover {
                    backdrop_class: "context-menu-backdrop",
                    class: "context-menu tab-context-menu",
                    style: format!("left: {}px; top: {}px;", position.0, position.1),
                    role: "menu",
                    contain_clicks: true,
                    contain_dismiss: true,
                    on_close: move |_| {
                        menu.set(None);
                        document::eval(&format!("document.getElementById('document-tab-{id}')?.focus();"));
                    },
                    div {
                    onkeydown: move |event| {
                        if event.key() == Key::Escape {
                            event.prevent_default(); event.stop_propagation(); menu.set(None);
                            document::eval(&format!("document.getElementById('document-tab-{id}')?.focus();"));
                        } else if let Some(step) = match event.key() {
                            Key::ArrowDown => Some("next"),
                            Key::ArrowUp => Some("previous"),
                            Key::Home => Some("first"),
                            Key::End => Some("last"),
                            _ => None,
                        } {
                            event.prevent_default(); event.stop_propagation();
                            document::eval(&format!(r#"(() => {{
                                const items = [...document.querySelectorAll('.tab-context-menu button:not(:disabled)')];
                                const index = items.indexOf(document.activeElement);
                                const next = {step:?} === 'first' ? 0 : {step:?} === 'last' ? items.length - 1 :
                                    (index + ({step:?} === 'next' ? 1 : -1) + items.length) % items.length;
                                items[next]?.focus();
                            }})();"#));
                        }
                    },
                    button {
                        class: "tab-menu-item", role: "menuitem",
                        disabled: !can_duplicate,
                        onclick: move |_| {
                            menu.set(None);
                            if let Some(copy) = state.duplicate_tab(id) {
                                document::eval(&format!("requestAnimationFrame(() => document.getElementById('document-tab-{copy}')?.focus());"));
                            }
                        },
                        Icon { name: IconName::CopyPlus }
                        {t!("tabs.duplicate").to_string()}
                    }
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
                        onclick: move |_| { menu.set(None); state.close_tab(id); focus_active_tab(state); },
                        Icon { name: IconName::Close }
                        "{t!(\"tabs.close\") }"
                    }
                    button {
                        class: "tab-menu-item", role: "menuitem",
                        disabled: pending.contains(&id),
                        onclick: move |_| { menu.set(None); state.close_other_tabs(id); focus_active_tab(state); },
                        "{t!(\"tabs.close_others\") }"
                    }
                    }
                    } }
                }
            }
        }
    }
}

fn focus_active_tab(state: AppState) {
    let active = state.tabs.peek().active;
    document::eval(&format!(
        "requestAnimationFrame(() => document.getElementById('document-tab-{active}')?.focus());"
    ));
}
