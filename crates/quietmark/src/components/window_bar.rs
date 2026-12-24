//! The window's own title bar: what the system's would have carried.
//!
//! A bar is any element with the class `window-bar`; the stylesheet makes it
//! the part of the window that is dragged (`app-region`), which hands moving,
//! snapping and the double click to the system. The handlers here answer the
//! same gestures where the WebView does not support that.

use dioxus::desktop::tao::event::{Event as TaoEvent, WindowEvent};
use dioxus::desktop::tao::window::ResizeDirection;
use dioxus::desktop::{use_wry_event_handler, window, DesktopContext};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::text::t;

/// Move the window by a press on an empty part of its bar.
pub fn drag_window(event: &Event<MouseData>) {
    if event.trigger_button() == Some(MouseButton::Primary) {
        window().drag();
    }
}

/// A double click on an empty part of the bar.
pub fn toggle_maximized() {
    let desktop = window();
    desktop.window.set_maximized(!desktop.window.is_maximized());
}

/// The application's mark and name, at the start of a main window's bar.
#[component]
pub fn WindowBrand() -> Element {
    rsx! {
        div {
            class: "window-brand",
            img {
                class: "window-brand-mark",
                src: crate::assets::app_icon_data_url(),
                alt: "",
                draggable: false,
            }
            span { class: "window-brand-name", "Quiet Mark" }
        }
    }
}

/// Minimize, maximize and close. Nothing is drawn where there is no window to
/// act on, which is how a component around it is rendered in a test.
#[component]
pub fn WindowButtons(#[props(default = true)] maximizable: bool) -> Element {
    if try_consume_context::<DesktopContext>().is_none() {
        return rsx! {};
    }
    rsx! { LiveWindowButtons { maximizable } }
}

#[component]
fn LiveWindowButtons(maximizable: bool) -> Element {
    let mut maximized = use_signal(|| window().window.is_maximized());
    use_wry_event_handler(move |event, _| {
        if let TaoEvent::WindowEvent {
            event: WindowEvent::Resized(_),
            window_id,
            ..
        } = event
        {
            let desktop = window();
            if *window_id == desktop.id() {
                let now = desktop.window.is_maximized();
                if *maximized.peek() != now {
                    maximized.set(now);
                }
            }
        }
    });

    let resize_label = if maximized() {
        t!("window.restore").to_string()
    } else {
        t!("window.maximize").to_string()
    };

    rsx! {
        if !maximized() {
            // The one edge the frame cannot answer for: the page covers it.
            div {
                class: "window-top-edge",
                "aria-hidden": "true",
                onmousedown: move |event| {
                    if event.trigger_button() == Some(MouseButton::Primary) {
                        event.stop_propagation();
                        let _ = window().window.drag_resize_window(ResizeDirection::North);
                    }
                },
            }
        }
        div {
            class: "window-buttons",
            // A press here is a button's, not the start of a drag.
            onmousedown: move |event| crate::components::popover::contain_press(&event),
            ondoubleclick: move |event| event.stop_propagation(),
            button {
                r#type: "button",
                class: "window-button",
                "aria-label": t!("window.minimize").to_string(),
                title: t!("window.minimize").to_string(),
                onclick: move |_| window().window.set_minimized(true),
                Icon { name: IconName::Minus, size: 18 }
            }
            if maximizable {
                button {
                    r#type: "button",
                    class: "window-button",
                    "aria-label": "{resize_label}",
                    title: "{resize_label}",
                    onclick: move |_| toggle_maximized(),
                    Icon {
                        name: if maximized() { IconName::Squares } else { IconName::Square },
                        size: 16,
                    }
                }
            }
            button {
                r#type: "button",
                class: "window-button window-button-close",
                "aria-label": t!("window.close").to_string(),
                title: t!("window.close").to_string(),
                onclick: move |_| window().close(),
                Icon { name: IconName::Close, size: 18 }
            }
        }
    }
}
