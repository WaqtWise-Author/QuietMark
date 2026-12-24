//! Cross-platform tests of the production tab/document models, without WebView2.
#![allow(dead_code, unused_imports)]
#[path = "../../../crates/quietmark/src/state/app_state/document/model.rs"]
mod document;
#[path = "../../../crates/quietmark/src/history.rs"]
mod history;
#[path = "../../../crates/quietmark/src/scroll_anchor.rs"]
mod scroll_anchor;
#[path = "../../../crates/quietmark/src/text.rs"]
mod text;
mod state {
    pub(crate) use crate::clipboard_state::AppState;
    pub use crate::document::{Document, DocumentContent, Unreadable};
    pub use crate::rendered_source::RenderedSource;
}
#[path = "../../../crates/quietmark/src/tabs.rs"]
mod tabs;

// Compile the production desktop label functions against the complete Action
// enum, and reuse their existing tests, without loading the native desktop.
mod desktop_labels {
    include!(concat!(env!("OUT_DIR"), "/desktop_labels.rs"));
}

#[cfg(test)]
mod desktop_contracts;

#[path = "../../../crates/quietmark/src/state/rendered_source.rs"]
mod rendered_source;

// Real Dioxus signals and VirtualDom; only the unrelated desktop state fields
// are omitted. The method, RenderedSource type and tests come from production.
mod clipboard_state {
    use crate::state::*;
    use dioxus::prelude::*;
    #[derive(Clone, Copy)]
    pub(crate) struct AppState {
        document: Signal<Document>,
        zoom_level: Signal<f64>,
        pub(crate) reload_trigger: Signal<usize>,
        rendered_source: Signal<Option<crate::rendered_source::RenderedSource>>,
        pub(crate) search_open: Signal<bool>,
        pub(crate) search_initial_text: Signal<Option<String>>,
        pub(crate) search_focus_request: Signal<u64>,
        pub(crate) search_query: Signal<Option<String>>,
        pub(crate) search_match_count: Signal<usize>,
        pub(crate) search_current_index: Signal<usize>,
    }
    impl Default for AppState {
        fn default() -> Self {
            Self {
                document: Signal::new(Document::default()),
                zoom_level: Signal::new(1.0),
                reload_trigger: Signal::new(0),
                rendered_source: Signal::new(None),
                search_open: Signal::new(false),
                search_initial_text: Signal::new(None),
                search_focus_request: Signal::new(0),
                search_query: Signal::new(None),
                search_match_count: Signal::new(0),
                search_current_index: Signal::new(0),
            }
        }
    }
    include!(concat!(env!("OUT_DIR"), "/clipboard_contracts.rs"));
}

// Logical positions/sizes have no platform services. These host stand-ins let
// the actual options method and tests run without loading Tao/GTK or WebView2.
mod window_policy {
    use quietmark_types::Theme;
    use std::path::PathBuf;
    type WindowId = u64;
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct LogicalSize<T> {
        width: T,
        height: T,
    }
    impl<T> LogicalSize<T> {
        fn new(width: T, height: T) -> Self {
            Self { width, height }
        }
    }
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct LogicalPosition<T> {
        x: T,
        y: T,
    }
    impl<T> LogicalPosition<T> {
        fn new(x: T, y: T) -> Self {
            Self { x, y }
        }
    }
    include!(concat!(env!("OUT_DIR"), "/window_policy.rs"));
}

mod config {
    pub use quietmark_config::*;
}

#[path = "../../../crates/quietmark/src/cli.rs"]
mod cli;

mod desktop_cli {
    use crate::cli::ThemeArg;
    use clap::{Parser, ValueEnum};
    use std::path::PathBuf;
    const VERSION: &str = "reader-test";
    include!(concat!(env!("OUT_DIR"), "/desktop_cli.rs"));
}

mod preferences_navigation {
    use crate::{components::icon::IconName, text::t};
    include!(concat!(env!("OUT_DIR"), "/preferences_navigation.rs"));
    #[test]
    fn no_window_or_startup_preferences_pane() {
        assert_eq!(PreferencesTab::ALL.len(), 5);
        assert!(PreferencesTab::ALL
            .iter()
            .all(|tab| tab.title() != "Window" && tab.title() != "Startup"));
    }
}
// Only the native window event transport is stubbed for the Preferences render.
mod events {
    pub type WindowId = u64;
    pub static CONTENT_ZOOM_CHANGED: std::sync::LazyLock<
        tokio::sync::broadcast::Sender<(WindowId, f64)>,
    > = std::sync::LazyLock::new(|| tokio::sync::broadcast::channel(32).0);
    pub struct ZoomSender;
    pub static SET_CONTENT_ZOOM_IN_WINDOW: ZoomSender = ZoomSender;
    impl ZoomSender {
        pub fn send(&self, _: (WindowId, f64)) -> Result<(), ()> {
            Ok(())
        }
    }
}
mod components {
    pub mod find {
        include!(concat!(env!("OUT_DIR"), "/find_component.rs"));
    }
    pub mod theme_selector {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/theme_selector.rs"
        ));
    }
    pub mod icon {
        include!(concat!(
            env!("QUIETMARK_DESKTOP_TEST_ROOT"),
            "/components/icon.rs"
        ));
    }
}
#[cfg(test)]
mod reading_ui;

// Only native action delivery is omitted for the Find SSR contract. Frontend
// navigation and keybinding resolution are exercised in their own test suites.
mod keybindings {
    pub use quietmark_keybindings::Action;
    pub mod dispatcher {
        use crate::{state::AppState, utils::task::spawn_detached};
        use dioxus::prelude::*;
        // Persistence is a native service; compile the production bridge with
        // an inert store while keeping its real Dioxus document calls.
        fn add_pinned_search(pattern: String) -> String {
            pattern
        }
        mod search {
            include!(concat!(env!("OUT_DIR"), "/find_dispatcher.rs"));
        }
        pub fn dispatch_action(_: &super::Action, _: crate::state::AppState) {}
    }
}
mod utils {
    pub mod task {
        pub fn spawn_detached(future: impl std::future::Future<Output = ()> + 'static) {
            dioxus::core::spawn_forever(future);
        }
    }
}
#[cfg(test)]
mod find_ui;

mod theme;

// Compile the complete new bridge against real Dioxus document APIs, while
// the focused AppState uses real signals and the production zoom methods.
#[path = "../../../crates/quietmark/src/components/app/wheel_zoom.rs"]
mod wheel_zoom_bridge;

mod current_zoom_hook {
    include!(concat!(env!("OUT_DIR"), "/current_zoom.rs"));
}
#[cfg(test)]
mod current_zoom_sync_tests;

#[path = "../../../crates/quietmark/src/window/preferences_geometry.rs"]
mod preferences_geometry;
