use crate::text::t;
use dioxus::document;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::theme::{fixed_theme, interface_theme, use_color_theme, Theme};

/// One button that goes to the other mode: a moon in light mode, a sun in
/// dark. The glyph is where the press leads, and so is the name it carries.
#[component]
pub fn ThemeSelector(current_theme: Signal<Theme>) -> Element {
    let page_theme = use_color_theme(current_theme);

    // Tell the page whenever either half of what it is painted in changes.
    use_effect(move || {
        let interface = interface_theme(current_theme());
        let page = page_theme();
        let script = crate::theme::theme_update_script(interface, page);
        tracing::info!(
            "Theme changed to: {} / {}",
            interface.as_str(),
            page.as_str()
        );
        spawn(async move {
            let _ = document::eval(&script).await;
        });
    });

    let (next, icon, title) = if fixed_theme(current_theme()) == Theme::Dark {
        (Theme::Light, IconName::Sun, t!("theme_selector.to_light"))
    } else {
        (Theme::Dark, IconName::Moon, t!("theme_selector.to_dark"))
    };
    let title = title.to_string();

    rsx! {
        button {
            class: "theme-toggle",
            title: title.clone(),
            "aria-label": title,
            onclick: move |evt| {
                evt.stop_propagation();
                let mut current_theme = current_theme;
                current_theme.set(next);
            },
            Icon { name: icon, size: 21 }
        }
    }
}
