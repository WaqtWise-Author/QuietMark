use crate::text::t;
use dioxus::prelude::*;

/// The way back to the value QuietMark ships with.
///
/// A setting only raises the question "what was this before I touched it?"
/// while it is not on the shipped value, so that is the only time the button
/// exists — and it names the value rather than hiding it in a tooltip, which
/// is the same answer given twice: what the default is, and how to take it.
///
/// Every control formats the value itself, out of what it already knows — a
/// slider from its unit and decimals, a card group from the title on the card
/// — so no call site restates a label that is written somewhere else.
#[component]
pub fn ResetLine(
    /// How the shipped value reads. `None` when the setting is already on it,
    /// or when there is nothing to offer.
    shipped: Option<String>,
    on_reset: EventHandler<()>,
) -> Element {
    // Keep a stable subtree while settings change; only its visibility and
    // text change when the value leaves or returns to its default.
    let hidden = shipped.is_none();
    let value = shipped.unwrap_or_default();

    rsx! {
        div {
            class: "preference-reset-line",
            hidden,
            button {
                r#type: "button",
                class: "preference-reset",
                disabled: hidden,
                onclick: move |_| on_reset.call(()),
                {t!("preferences.controls.reset", value = value).to_string()}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dioxus::core::{Mutation, NoOpMutations};
    use std::cell::Cell;

    thread_local! {
        static VALUE: Cell<Option<Signal<Option<String>>>> = const { Cell::new(None) };
    }

    fn app() -> Element {
        let value = use_signal(|| None::<String>);
        VALUE.with(|slot| slot.set(Some(value)));
        rsx! { ResetLine { shipped: value(), on_reset: move |_| {} } }
    }

    #[test]
    fn changing_or_resetting_a_value_keeps_the_control_mounted() {
        let mut dom = VirtualDom::new(app);
        dom.rebuild(&mut NoOpMutations);
        for value in [
            Some("Light".to_string()),
            None,
            Some("Dark".to_string()),
            None,
        ] {
            dom.in_runtime(|| VALUE.with(|slot| slot.get().unwrap().set(value)));
            let mutations = dom.render_immediate_to_vec();
            assert!(mutations.edits.iter().all(|edit| !matches!(
                edit,
                Mutation::Remove { .. }
                    | Mutation::ReplaceWith { .. }
                    | Mutation::LoadTemplate { .. }
            )));
            assert!(dioxus_ssr::render(&dom).contains("preference-reset-line"));
        }
    }
}
