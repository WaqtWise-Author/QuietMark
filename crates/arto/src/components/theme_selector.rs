use crate::text::t;
use dioxus::document;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::theme::{fixed_theme, use_color_theme, Theme};

#[component]
pub fn ThemeSelector(current_theme: Signal<Theme>) -> Element {
    let resolved_theme = use_color_theme(current_theme);

    // Dispatch custom event when resolved theme changes
    use_effect(move || {
        let theme = resolved_theme();
        let script = crate::theme::theme_update_script(theme);
        tracing::info!("Theme changed to: {}", theme.as_str());
        spawn(async move {
            let _ = document::eval(&script).await;
        });
    });

    // Expansion state for dropdown menu
    let mut is_expanded = use_signal(|| false);

    // Listen for clicks outside the theme selector
    use_hook(|| {
        spawn(async move {
            loop {
                let _ = document::eval(
                    r#"
                    await new Promise((resolve) => {
                        const handler = (e) => {
                            const selector = e.target.closest('.theme-selector');
                            if (!selector) {
                                // Outside click, resolve to close expanded.
                                resolve();
                            } else {
                                // Inside click, re-listen mousedown event.
                                document.addEventListener('mousedown', handler, { once: true });
                            }
                        };
                        document.addEventListener('mousedown', handler, { once: true });
                    })
                    "#,
                )
                .await;

                // Only close if actually expanded
                if is_expanded() {
                    is_expanded.set(false);
                }
            }
        });
    });

    let selected = fixed_theme(current_theme());
    let current_icon = if selected == Theme::Dark {
        IconName::Moon
    } else {
        IconName::Sun
    };
    let current_title = theme_title(selected);
    let themes = [
        (Theme::Light, IconName::Sun, theme_title(Theme::Light)),
        (Theme::Dark, IconName::Moon, theme_title(Theme::Dark)),
    ];

    rsx! {
        div {
            class: "theme-selector",

            // Main button (current theme)
            button {
                class: "theme-selector-main",
                "aria-expanded": if is_expanded() { "true" } else { "false" },
                "aria-haspopup": "menu",
                // No `title`: it would land on the list this opens. See the
                // app menu's glyph in `components::header`.
                "aria-label": current_title,
                onmousedown: move |evt| {
                    evt.stop_propagation();
                },
                // The glyph identifies the current fixed mode; the menu
                // offers Light and Dark explicitly.
                onclick: move |evt| {
                    evt.stop_propagation();
                    is_expanded.set(!is_expanded());
                },
                Icon { name: current_icon }
            }

            // Exactly two selectable fixed modes.
            div {
                class: "theme-selector-dropdown",
                class: if is_expanded() { "theme-selector-dropdown--expanded" },
                role: "menu",
                onmousedown: move |evt| {
                    evt.stop_propagation();
                },

                for (theme, icon, title) in themes {
                    button {
                        class: "theme-option",
                        class: if theme == selected { "active" },
                        role: "menuitemradio",
                        "aria-checked": if theme == selected { "true" } else { "false" },
                        "aria-label": title.clone(),
                        title: title,
                        onmousedown: move |evt| {
                            evt.stop_propagation();
                        },
                        onclick: move |evt| {
                            evt.stop_propagation();
                            let mut current_theme = current_theme;
                            current_theme.set(theme);
                            is_expanded.set(false);
                        },
                        Icon { name: icon }
                    }
                }
            }
        }
    }
}

fn theme_title(theme: Theme) -> String {
    if fixed_theme(theme) == Theme::Dark {
        t!("theme_selector.dark").to_string()
    } else {
        t!("theme_selector.light").to_string()
    }
}
