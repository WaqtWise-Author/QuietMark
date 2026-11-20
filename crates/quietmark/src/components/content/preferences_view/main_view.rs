use super::current_zoom::use_current_content_zoom;
use super::tabs::{
    about_tab::AboutTab, appearance_tab::AppearanceTab, keybindings_tab::KeybindingsTab,
    markdown_tab::MarkdownTab, panel_tab::PanelTab, reading_tab::ReadingTab,
    startup_tab::StartupTab, window_tab::WindowTab,
};
use crate::components::icon::{Icon, IconName};
use crate::config::{Config, CONFIG, CONFIG_CHANGED_BROADCAST, CONFIG_SAVE_ERROR};
use crate::text::t;
use crate::window::preferences::PreferencesSnapshot;
use dioxus::prelude::*;
use parking_lot::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum PreferencesTab {
    #[default]
    Appearance,
    Markdown,
    Reading,
    Panel,
    Window,
    Startup,
    Keybindings,
    About,
}

impl PreferencesTab {
    /// The panes in the order the navigation lists them.
    const ALL: [Self; 7] = [
        Self::Appearance,
        Self::Markdown,
        Self::Reading,
        Self::Panel,
        Self::Window,
        Self::Startup,
        Self::Keybindings,
    ];

    fn title(self) -> String {
        match self {
            Self::Appearance => t!("preferences.tabs.appearance"),
            Self::Markdown => t!("preferences.tabs.markdown"),
            Self::Reading => t!("preferences.tabs.reading"),
            Self::Panel => t!("preferences.tabs.panel"),
            Self::Window => t!("preferences.tabs.window"),
            Self::Startup => t!("preferences.tabs.startup"),
            Self::Keybindings => t!("preferences.tabs.keybindings"),
            Self::About => t!("preferences.tabs.about"),
        }
        .to_string()
    }

    fn icon(self) -> IconName {
        match self {
            Self::Appearance => IconName::SunMoon,
            Self::Markdown => IconName::Markdown,
            Self::Reading => IconName::Book,
            Self::Panel => IconName::Sidebar,
            Self::Window => IconName::AppWindow,
            Self::Startup => IconName::Power,
            Self::Keybindings => IconName::Command,
            Self::About => IconName::InfoCircle,
        }
    }
}

/// Remember the last selected tab in memory
static LAST_PREFERENCES_TAB: LazyLock<RwLock<PreferencesTab>> =
    LazyLock::new(|| RwLock::new(PreferencesTab::default()));

/// Set the preferences tab to About (called from menu)
pub fn set_preferences_tab_to_about() {
    *LAST_PREFERENCES_TAB.write() = PreferencesTab::About;
}

/// How long an edit is left alone before it is applied.
///
/// A slider fires all through a drag, so the writes are coalesced; short
/// enough that a click still looks immediate.
const SETTLE: Duration = Duration::from_millis(200);

/// An edit waiting out [`SETTLE`], held outside the component.
///
/// Not a signal: the window can be closed while an edit is still settling, and
/// what flushes it then runs as the page is being torn down, where the page's
/// own signals are no longer safe to read.
#[derive(Default)]
struct PendingEdit {
    config: parking_lot::Mutex<Option<(Config, Config)>>,
    /// Which edit the settling tasks are waiting for. A task that wakes to
    /// find the number moved on has been overtaken and does nothing.
    ticket: AtomicU64,
}

impl PendingEdit {
    /// Queue the latest draft, or cancel an earlier draft when it was undone.
    fn stage(&self, edited: Config, current: &Config) -> Option<u64> {
        let mut pending = self.config.lock();
        let ticket = self.ticket.fetch_add(1, Ordering::Relaxed) + 1;
        let baseline = pending.as_ref().map_or(current, |(_, baseline)| baseline);
        if edited == *baseline {
            *pending = None;
            None
        } else {
            *pending = Some((edited, baseline.clone()));
            Some(ticket)
        }
    }

    /// Write the edit out and tell every window about it.
    fn flush(&self, ticket: Option<u64>) {
        let mut pending = self.config.lock();
        if ticket.is_some_and(|ticket| self.ticket.load(Ordering::Relaxed) != ticket) {
            return;
        }
        let Some((edited, baseline)) = pending.take() else {
            return;
        };
        let mut current = CONFIG.write();
        let previous = current.clone();
        let errors = edited.save_changes(&baseline, &mut current);
        let changed = *current != previous;
        drop(current);
        let message = errors
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        for error in errors {
            tracing::error!(%error, "Failed to save configuration");
        }
        CONFIG_SAVE_ERROR.send_replace((!message.is_empty()).then_some(message));
        if changed {
            CONFIG_CHANGED_BROADCAST.send(()).ok();
        }
    }
}

/// Apply every edit as it is made.
///
/// There is no Save button. A setting the reader changed is a decision, not a
/// draft: it goes into the live configuration, out to the windows reading it,
/// and on to disk. Closing the window flushes any remaining draft, and
/// the pane shows write errors.
fn use_auto_save(mut config: Signal<Config>) {
    let pending = use_hook(|| Arc::new(PendingEdit::default()));

    use_effect({
        let pending = pending.clone();
        move || {
            // Reading the whole configuration subscribes this to every field.
            let edited = config();
            let current = CONFIG.read().clone();
            let Some(ticket) = pending.stage(edited, &current) else {
                return;
            };

            // Detached, because the write has to happen even if the window
            // that started it is gone by the time it comes due.
            let pending = pending.clone();
            crate::utils::task::spawn_detached(async move {
                tokio::time::sleep(SETTLE).await;
                pending.flush(Some(ticket));
            });
        }
    });

    // The file can change under the page — edited by hand while it is open —
    // and the page has to show what the next edit will be made to: saving an
    // edit on top of what it loaded would write the hand edit away. An edit
    // still settling here is newer than either, so it is left to land.
    use_future({
        let pending = pending.clone();
        move || {
            let pending = pending.clone();
            async move {
                let mut rx = CONFIG_CHANGED_BROADCAST.subscribe();
                while rx.recv().await.is_ok() {
                    let current = CONFIG.read().clone();
                    if pending.config.lock().is_none() && *config.peek() != current {
                        config.set(current);
                    }
                }
            }
        }
    });

    // Closing the window is not a way to take an edit back, so one that has
    // not settled yet is written on the way out rather than waited for.
    use_drop(move || {
        pending.flush(None);
    });
}

#[component]
pub fn PreferencesView(snapshot: PreferencesSnapshot, config: Signal<Config>) -> Element {
    let mut active_tab = use_signal(|| *LAST_PREFERENCES_TAB.read());

    // Current content zoom follows the reader while this window stays open.
    // These notifications do not write config or issue another zoom command.
    let sidebar_zoom = use_signal(|| snapshot.sidebar_zoom_level);
    let content_zoom = use_signal(|| snapshot.content_zoom_level);
    use_current_content_zoom(snapshot.window_id, content_zoom);

    use_auto_save(config);
    let mut save_error = use_signal(|| CONFIG_SAVE_ERROR.borrow().clone());
    use_future(move || async move {
        let mut errors = CONFIG_SAVE_ERROR.subscribe();
        loop {
            let message = errors.borrow_and_update().clone();
            save_error.set(message);
            if errors.changed().await.is_err() {
                break;
            }
        }
    });

    // A theme picked here is worn by the window while the page is open, so a
    // dark theme can be judged from light mode. It is dropped with the page,
    // which is what lets the mode decide again.
    use_drop(crate::theme::clear_theme_preview);

    let current_tab = active_tab();
    let mut select = move |tab: PreferencesTab| {
        active_tab.set(tab);
        *LAST_PREFERENCES_TAB.write() = tab;
    };

    rsx! {
        div {
            class: "preferences-page",

            div {
                class: "preferences-page-body",

                nav {
                    class: "preferences-nav",
                    role: "tablist",
                    "aria-label": t!("preferences.sections_label").to_string(),

                    for tab in PreferencesTab::ALL {
                        button {
                            key: "{tab.title()}",
                            class: if current_tab == tab { "nav-tab active" } else { "nav-tab" },
                            role: "tab",
                            "aria-selected": current_tab == tab,
                            onclick: move |_| select(tab),
                            Icon { name: tab.icon(), size: 18 }
                            span { "{tab.title()}" }
                        }
                    }

                    // Spacer to push About to bottom
                    div { class: "nav-spacer" }

                    button {
                        class: if current_tab == PreferencesTab::About { "nav-tab active" } else { "nav-tab" },
                        role: "tab",
                        "aria-selected": current_tab == PreferencesTab::About,
                        onclick: move |_| select(PreferencesTab::About),
                        Icon { name: PreferencesTab::About.icon(), size: 18 }
                        span { "{PreferencesTab::About.title()}" }
                    }
                }

                div {
                    class: "preferences-settings",
                    role: "tabpanel",

                    if current_tab != PreferencesTab::About {
                        div {
                            class: "preferences-settings-header",
                            h2 { class: "preferences-pane-title", "{current_tab.title()}" }
                        }
                    }

                    if let Some(error) = save_error() {
                        p {
                            role: "alert",
                            {t!("preferences.save_error", error = error).to_string()}
                        }
                    }

                    match current_tab {
                        PreferencesTab::Appearance => rsx! {
                            AppearanceTab { config }
                        },
                        PreferencesTab::Markdown => rsx! {
                            MarkdownTab { config }
                        },
                        PreferencesTab::Reading => rsx! {
                            ReadingTab {
                                config,
                                window_id: snapshot.window_id,
                                current_zoom: content_zoom,
                            }
                        },
                        PreferencesTab::Panel => rsx! {
                            PanelTab {
                                config,
                                window_id: snapshot.window_id,
                                current_width: snapshot.sidebar_width,
                                current_zoom: sidebar_zoom,
                            }
                        },
                        PreferencesTab::Window => rsx! {
                            WindowTab {
                                config,
                                current_directory: snapshot.directory.clone(),
                                current_size: snapshot.window_size,
                                current_position: snapshot.window_position,
                            }
                        },
                        PreferencesTab::Startup => rsx! {
                            StartupTab { config }
                        },
                        PreferencesTab::Keybindings => rsx! {
                            KeybindingsTab { config }
                        },
                        PreferencesTab::About => rsx! {
                            AboutTab {}
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn undo_before_auto_save_cancels_the_older_draft() {
        let pending = PendingEdit::default();
        let current = Config::default();
        let mut edited = current.clone();
        edited.reading.show_time = !current.reading.show_time;
        let old_ticket = pending.stage(edited, &current).unwrap();
        assert_eq!(pending.stage(current.clone(), &current), None);
        assert!(pending.config.lock().is_none());
        assert_ne!(pending.ticket.load(Ordering::Relaxed), old_ticket);
    }

    #[test]
    fn only_the_latest_edit_is_kept_for_auto_save() {
        let pending = PendingEdit::default();
        let current = Config::default();
        let mut edited = current.clone();
        edited.reading.words_per_minute = 300;
        let old_ticket = pending.stage(edited.clone(), &current).unwrap();
        edited.reading.words_per_minute = 400;
        let latest_ticket = pending.stage(edited.clone(), &current).unwrap();
        assert_ne!(latest_ticket, old_ticket);
        assert_eq!(pending.ticket.load(Ordering::Relaxed), latest_ticket);
        pending.flush(Some(old_ticket));
        assert_eq!(*pending.config.lock(), Some((edited, current)));
    }
}
