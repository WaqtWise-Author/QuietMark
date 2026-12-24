use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

/// A panel over the page that a click anywhere else puts away.
///
/// The backdrop is drawn beside the panel rather than around it, so each
/// is placed by its own class and the panel's position never depends on the
/// backdrop's box.
///
/// A press on either is the popover's alone. What it opens from can answer
/// presses of its own — the window's bar takes one as the start of a drag, and
/// the system then keeps the release, so the click it would have ended in
/// never arrives.
#[component]
pub fn Popover(
    backdrop_class: &'static str,
    #[props(into)] class: String,
    #[props(default)] style: Option<String>,
    #[props(default)] role: Option<&'static str>,
    /// Keep a press on the popover from clearing the page's text selection,
    /// which a menu acting on that selection needs.
    #[props(default)]
    keep_selection: bool,
    /// Stop the click that puts the popover away at the backdrop, for a
    /// popover inside a row that would otherwise take the click as its own.
    #[props(default)]
    contain_dismiss: bool,
    /// Stop clicks inside the panel at the panel.
    #[props(default)]
    contain_clicks: bool,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        div {
            class: backdrop_class,
            ondoubleclick: move |evt| evt.stop_propagation(),
            onmousedown: move |evt| {
                contain_press(&evt);
                if keep_selection {
                    evt.prevent_default();
                }
            },
            onclick: move |evt| {
                if contain_dismiss {
                    evt.stop_propagation();
                }
                on_close.call(());
            },
        }
        div {
            class,
            style,
            role,
            ondoubleclick: move |evt| evt.stop_propagation(),
            onmousedown: move |evt| {
                contain_press(&evt);
                if keep_selection {
                    evt.prevent_default();
                }
            },
            onclick: move |evt| {
                if contain_clicks {
                    evt.stop_propagation();
                }
            },
            {children}
        }
    }
}

/// Keep a primary press from what the element is drawn in. The others go on:
/// the side buttons are the page's, for going back and forward.
pub(crate) fn contain_press(event: &Event<MouseData>) {
    if event.trigger_button() == Some(MouseButton::Primary) {
        event.stop_propagation();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_backdrop_is_drawn_beside_the_panel() {
        let html = render(|| {
            rsx! {
                Popover {
                    backdrop_class: "menu-backdrop",
                    class: "menu",
                    on_close: |_| {},
                    span { "row" }
                }
            }
        });

        assert_eq!(
            html,
            r#"<div class="menu-backdrop"></div><div class="menu"><span>row</span></div>"#
        );
    }

    #[test]
    fn the_panel_carries_its_place_and_role() {
        let html = render(|| {
            rsx! {
                Popover {
                    backdrop_class: "menu-backdrop",
                    class: "menu",
                    style: "left: 1px;".to_string(),
                    role: "menu",
                    on_close: |_| {},
                }
            }
        });

        assert_eq!(
            html,
            r#"<div class="menu-backdrop"></div><div class="menu" style="left: 1px;" role="menu"></div>"#
        );
    }

    thread_local! {
        static BAR_PRESSES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    }

    /// How many presses reach a bar the popover is drawn in, one press of
    /// `button` on each of the popover's own two elements.
    fn presses_reaching_the_bar(button: MouseButton) -> u32 {
        use dioxus::core::Mutation;
        use dioxus::html::geometry::{
            ClientPoint, Coordinates, ElementPoint, PagePoint, ScreenPoint,
        };

        fn bar() -> Element {
            rsx! {
                div {
                    onmousedown: |_| BAR_PRESSES.set(BAR_PRESSES.get() + 1),
                    Popover {
                        backdrop_class: "menu-backdrop",
                        class: "menu",
                        on_close: |_| {},
                    }
                }
            }
        }

        dioxus::html::set_event_converter(Box::new(dioxus::html::SerializedHtmlEventConverter));
        BAR_PRESSES.set(0);
        let mut dom = VirtualDom::new(bar);
        let pressed: Vec<_> = dom
            .rebuild_to_vec()
            .edits
            .iter()
            .filter_map(|edit| match edit {
                Mutation::NewEventListener { name, id } if name == "mousedown" => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(pressed.len(), 3, "the bar, the backdrop and the panel");

        let mut reached = Vec::new();
        for id in pressed {
            BAR_PRESSES.set(0);
            let data = dioxus::html::PlatformEventData::new(Box::new(
                dioxus::html::SerializedMouseData::new(
                    Some(button),
                    button.into(),
                    Coordinates::new(
                        ScreenPoint::zero(),
                        ClientPoint::zero(),
                        ElementPoint::zero(),
                        PagePoint::zero(),
                    ),
                    Modifiers::empty(),
                ),
            ));
            dom.runtime().handle_event(
                "mousedown",
                Event::new(
                    std::rc::Rc::new(data) as std::rc::Rc<dyn std::any::Any>,
                    true,
                ),
                id,
            );
            reached.push(BAR_PRESSES.get());
        }
        // One of the three is the bar itself, which always hears its own.
        reached.iter().sum::<u32>() - 1
    }

    #[test]
    fn a_press_on_the_popover_is_not_a_press_on_what_it_is_drawn_in() {
        assert_eq!(presses_reaching_the_bar(MouseButton::Primary), 0);
    }

    #[test]
    fn the_side_buttons_are_heard_through_the_popover() {
        assert_eq!(presses_reaching_the_bar(MouseButton::Fourth), 2);
    }
}
