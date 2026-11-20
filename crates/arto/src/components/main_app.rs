use crate::ipc::OpenEvent;
use crate::state::{Document, PersistedState};
use crate::window::settings;

use dioxus::desktop::window;

use dioxus::prelude::*;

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
            let document = files.next().map(Document::new).unwrap_or_default();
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

    // What the launch asked of the window itself. The geometry was applied
    // when the window was built (see `run`); the theme is a prop, so it is
    // applied here — and the two have to agree, because the custom index was
    // already written in the theme the launch named.
    let window_options = match &first_event {
        Some(OpenEvent::Open(request)) => request.window,
        Some(OpenEvent::Reopen { window, .. }) => *window,
        None => Default::default(),
    };

    // Get initial configuration values
    let directory_pref = settings::get_directory_preference(is_first_window);
    let theme_pref = settings::get_theme_preference(is_first_window);
    let sidebar_pref = settings::get_sidebar_preference(is_first_window);
    let content_full_width = settings::get_content_full_width_preference();
    let zoom_pref = settings::get_zoom_preference(is_first_window);

    let temps: Vec<_> = match directory_override {
        Some(directory) => vec![directory],
        None => {
            let restored = settings::get_startup_roots();
            if restored.is_empty() {
                crate::window::main::resolve_directory(directory_pref.directory, &document)
                    .or_else(|| PersistedState::load().directory)
                    .into_iter()
                    .collect()
            } else {
                restored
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
