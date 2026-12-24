use crate::ipc::OpenEvent;
use crate::roots::{Origin, Roots};
use crate::state::Document;
use crate::window::settings;

use dioxus::desktop::window;

use dioxus::prelude::*;
use std::path::{Path, PathBuf};

// ============================================================================
// MainApp component
// ============================================================================

#[component]
pub fn MainApp() -> Element {
    use_hook(|| {
        // Set chrome inset (window frame offset) - only first call takes effect
        let win = &window().window;
        if let (Ok(inner), Ok(outer)) = (win.inner_position(), win.outer_position()) {
            crate::window::set_chrome_inset((inner.x - outer.x) as f64, (inner.y - outer.y) as f64);
        }
    });

    // Consume the launch once. Re-rendering MainApp must not consume another
    // IPC request or reset the initial tab list.
    let first_event = use_hook(crate::ipc::try_pop_first_event);
    if first_event.is_some() {
        tracing::debug!(?first_event, "Received initial open event from IPC queue");
    } else {
        tracing::debug!("No initial event, the window opens on the welcome page");
    }

    // A multi-file launch opens one window with a tab for each file.
    let is_first_window = true;
    let (document, rest, directory_override) = match &first_event {
        Some(OpenEvent::Open(request)) => {
            let mut files = request.files.iter();
            let document = files.next().map(Document::resumed).unwrap_or_default();
            (
                document,
                files.cloned().collect::<Vec<_>>(),
                request.directory.clone(),
            )
        }
        // Launched with nothing to read: the window opens on the welcome
        // page, the same as a window made with Cmd+N or a document put down
        // with Cmd+T. A window with nothing in it says what there is to read
        // rather than explaining that nothing is open.
        _ => (Document::default(), Vec::new(), None),
    };

    // What the launch asked of the window itself. Every reader begins maximized; the theme is a prop, so it is
    // applied here — and the two have to agree, because the custom index was
    // already written in the theme the launch named.
    let window_options = match &first_event {
        Some(OpenEvent::Open(request)) => request.window,
        Some(OpenEvent::Reopen { window, .. }) => *window,
        None => Default::default(),
    };

    // Get initial configuration values
    let directory_pref = settings::get_directory_preference(is_first_window);
    let theme_pref = settings::get_theme_preference();
    let sidebar_pref = settings::get_sidebar_preference();
    let content_full_width = settings::get_content_full_width_preference();
    let zoom_pref = settings::get_zoom_preference();

    let temps: Vec<_> = match directory_override {
        Some(directory) => vec![directory],
        None => {
            let restored = settings::get_startup_roots();
            if restored.is_empty() {
                crate::window::main::resolve_directory(directory_pref.directory, &document)
                    .into_iter()
                    .collect()
            } else {
                holding(restored, document.file())
            }
        }
    };

    rsx! {
        crate::components::app::App {
            document: document,
            initial_files: rest,
            temps: temps,
            theme: window_options.theme.unwrap_or(theme_pref.theme),
            content_full_width,
            sidebar_pinned: sidebar_pref.pinned,
            sidebar_width: sidebar_pref.width,
            sidebar_show_all_files: sidebar_pref.show_all_files,
            sidebar_zoom_level: sidebar_pref.zoom_level,
            zoom_level: zoom_pref.zoom_level,
        }
    }
}

/// The folders to come back to, less those that say nothing about `file`.
///
/// A window opened on a document is where that document is, the same as one
/// that was open already when the document arrived.
fn holding(restored: Vec<PathBuf>, file: Option<&Path>) -> Vec<PathBuf> {
    let mut roots = Roots::new(Vec::new(), restored);
    if let Some(file) = file {
        let decision = roots.decide(file, Origin::Implicit);
        roots.apply(&decision);
    }
    roots.temps().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_opened_on_a_document_is_in_that_documents_folder() {
        // Real folders: a path that names nothing is compared as it is
        // written, and one that happens to exist is not.
        let home = tempfile::tempdir().unwrap();
        let (kept, other) = (home.path().join("kept"), home.path().join("other"));
        let (inside, outside) = (kept.join("sub/x.md"), other.join("x.md"));
        for file in [&inside, &outside] {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "").unwrap();
        }
        let restored = || vec![kept.clone()];

        assert_eq!(holding(restored(), Some(&outside)), [other]);
        assert_eq!(holding(restored(), Some(&inside)), restored());
        assert_eq!(holding(restored(), None), restored());
    }
}
