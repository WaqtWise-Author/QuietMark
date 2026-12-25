use crate::text::t;
use chrono::Local;
use dioxus::prelude::*;
use std::path::PathBuf;

use crate::bookmarks::BOOKMARKS;
use crate::components::document_name::DocumentName;
use crate::components::icon::{Icon, IconName};
use crate::keybindings::{shortcut_hint, Action};
use crate::state::{AppState, Face};
use crate::visits::{Visit, VISITS};

/// How many documents the welcome page offers before deferring to the Recent face.
///
/// A landing screen is for picking up where reading left off, not for
/// browsing years; the panel's face is the browser.
const MAX_ROWS: usize = 24;

/// What a window shows when it is not showing a document.
///
/// A window with nothing open used to explain that nothing was open. This
/// says instead what there is to read: the documents last read, and the
/// places kept. It is the same history the Recent face draws.
#[component]
pub fn WelcomeView() -> Element {
    let mut state = use_context::<AppState>();
    let mut revision = use_signal(|| 0u32);

    // Anything this page lists, changing anywhere: a document read in another
    // window, a folder kept in this one.
    use_future(move || async move {
        let mut visited = VISITS.subscribe();
        let mut bookmarked = BOOKMARKS.subscribe();
        loop {
            let changed = tokio::select! {
                result = visited.recv() => result.is_ok(),
                result = bookmarked.recv() => result.is_ok(),
            };
            if !changed {
                break;
            }
            *revision.write() += 1;
        }
    });

    // Read so a recorded visit or a new place redraws; the numbers say nothing.
    let _ = revision();
    let _ = state.visits_revision.read();

    let now = Local::now();

    let visits = VISITS.read();
    let recent: Vec<Visit> = visits.items.iter().take(MAX_ROWS).cloned().collect();
    let more_recent = visits.items.len() > recent.len();
    let groups = crate::visits::group(&recent, now);
    let bookmarks = BOOKMARKS.read();
    let all_places = bookmarks.places();
    let places: Vec<PathBuf> = all_places.iter().take(MAX_ROWS).cloned().collect();
    let more_places = all_places.len() > places.len();
    drop(bookmarks);

    rsx! {
        div {
            class: "welcome",

            div {
                class: "welcome-content",

                // The app's mark. A window with no document in it is the one
                // screen with nothing for it to take attention away from.
                div {
                    class: "welcome-mark",
                    img {
                        class: "welcome-app-icon",
                        src: crate::assets::app_icon_data_url(),
                        alt: "",
                        width: "96",
                        height: "96",
                    }
                    h1 { class: "welcome-app-title", "Quiet Mark" }
                }

                p {
                    class: "welcome-hint",
                    {t!("welcome.hint.before_key").to_string()}
                    " "
                    kbd { class: "welcome-key", {shortcut_hint(Action::FileOpen)} }
                    " "
                    {t!("welcome.hint.after_key").to_string()}
                }

                div {
                    class: "welcome-columns",

                    // What is kept, on the left: a short list that answers
                    // "where do I go" rather than "what was I doing".
                    div {
                        class: "welcome-column welcome-column-side",

                        div {
                            h2 {
                                class: "welcome-heading",
                                Icon { name: IconName::Folder, size: 16 }
                                {t!("welcome.places.heading").to_string()}
                            }

                            if places.is_empty() {
                                p {
                                    class: "welcome-empty",
                                    {t!("welcome.places.empty").to_string()}
                                }
                            }

                            for place in places {
                                WelcomeRow {
                                    key: "{place.display()}",
                                    path: place.clone(),
                                    icon: IconName::Folder,
                                    when: when_read(crate::visits::last_read_under(&place), now),
                                    on_pick: move |place: PathBuf| state.add_root(&place),
                                }
                            }

                            if more_places {
                                button {
                                    class: "welcome-more",
                                    onclick: move |_| state.show_face(Face::Places),
                                    {t!("welcome.places.all").to_string()}
                                }
                            }
                        }
                    }

                    // What has been read, on the right: the longest list, and
                    // the one a reader scans rather than picks from.
                    div {
                        class: "welcome-column",
                        h2 {
                            class: "welcome-heading",
                            Icon { name: IconName::History, size: 16 }
                            {t!("welcome.recent.heading").to_string()}
                        }

                        if groups.is_empty() {
                            p {
                                class: "welcome-empty",
                                {t!("welcome.recent.empty").to_string()}
                            }
                        }

                        for (bucket, entries) in groups {
                            div { class: "welcome-group", "{bucket.heading()}" }
                            for visit in entries {
                                WelcomeRow {
                                    // The day is part of the key: a document
                                    // read on two days is a row under each,
                                    // and two siblings with one key are one
                                    // row to the renderer.
                                    key: "{visit.at}:{visit.path.display()}",
                                    path: visit.path.clone(),
                                    icon: IconName::File,
                                    when: crate::visits::short_when(visit.at, now),
                                    on_pick: move |path: PathBuf| state.open_file(&path),
                                }
                            }
                        }

                        // The list is a landing, not a browser: what does not
                        // fit is one row away, in the face that holds it all.
                        if more_recent {
                            button {
                                class: "welcome-more",
                                onclick: move |_| state.show_face(Face::Recent),
                                {t!("welcome.recent.all").to_string()}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// When something was last read, worded for a row, or nothing at all.
fn when_read(at: Option<chrono::DateTime<Local>>, now: chrono::DateTime<Local>) -> String {
    at.map(|at| crate::visits::short_when(at, now))
        .unwrap_or_default()
}

/// One offer on the landing page: a document to read, or a folder to work in.
///
/// Which of the two it is shows in its glyph and in what picking it does; the
/// row itself is the same, because both columns are lists of one thing to
/// go to next.
#[component]
fn WelcomeRow(
    path: PathBuf,
    icon: IconName,
    when: String,
    on_pick: EventHandler<PathBuf>,
) -> Element {
    rsx! {
        div {
            class: "welcome-row",
            title: "{path.display()}",
            onclick: {
                let path = path.clone();
                move |_| on_pick.call(path.clone())
            },
            Icon { name: icon, size: 18 }
            span {
                class: "welcome-row-name",
                DocumentName { path: path.clone() }
            }
            if !when.is_empty() {
                span { class: "welcome-row-when", "{when}" }
            }
        }
    }
}
