mod capture_listener;
mod drag_drop_overlay;
mod drop_handlers;
mod full_screen;
mod goto_listener;
mod keybinding_engine;
mod listeners;
mod mouse_navigation;
mod ready_reporter;
mod selection_listener;
mod shortcut_overlay;
mod wheel_zoom;

use dioxus::desktop::tao::dpi::{LogicalPosition, LogicalSize};
use dioxus::desktop::tao::event::{Event as TaoEvent, WindowEvent};

use dioxus::desktop::{use_wry_event_handler, window};
use dioxus::document;
use dioxus::prelude::*;
use dioxus_core::use_drop;
use std::path::PathBuf;
use std::rc::Rc;

use super::content::{
    close_context_menu, use_search_handler, Content, ContentContextMenu, CONTENT_CONTEXT_MENU,
};
use super::header::Header;
use super::sidebar::context_menu::SidebarContextMenuHost;
use super::sidebar::Sidebar;
use crate::assets::main_script_url;

use crate::state::{AppState, Document, PersistedState};
use crate::theme::Theme;

use crate::components::window_bar::{drag_window, toggle_maximized, WindowBrand, WindowButtons};
use capture_listener::setup_capture_listener;
use drag_drop_overlay::DragDropOverlay;
use drop_handlers::handle_dropped_files;
use goto_listener::setup_goto_listener;
use keybinding_engine::setup_keybinding_engine;
use listeners::setup_window_listeners;
use mouse_navigation::setup_mouse_navigation;
use ready_reporter::setup_ready_reporter;
use selection_listener::setup_selection_listener;
use shortcut_overlay::{
    build_shortcut_help_items, close_shortcut_overlay, split_shortcut_help_columns,
    ShortcutHelpOverlay, ShortcutOverlayVisibility,
};

#[component]
pub fn App(
    // The document to open in this window, if there is one.
    document: Document,
    #[props(default)] initial_files: Vec<PathBuf>,
    #[props(default)] transferred_from: Option<(
        dioxus::desktop::tao::window::WindowId,
        crate::tabs::TabId,
    )>,
    // Temporary roots this window starts with, beside the places (resolved
    // by the window's creator or by MainApp). Empty means the tree shows the
    // places alone, rather than scanning an arbitrary directory.
    temps: Vec<PathBuf>,
    theme: Theme, // The fixed Light/Dark desktop preference
    content_full_width: bool,
    sidebar_pinned: bool,
    sidebar_width: f64,
    sidebar_show_all_files: bool,
    sidebar_zoom_level: f64,
    zoom_level: f64,
) -> Element {
    crate::hooks::icon_size::use_icon_size(None);
    let mut state = use_context_provider(|| {
        let mut app_state = AppState::new(theme);
        // A window arrives with the place to open at recorded in the
        // document's history: where its original had reached, or where the
        // reader left off.
        if let Some(entry) = document.history.current() {
            app_state
                .pending_scroll_anchor
                .set(Some(entry.scroll_anchor));
            app_state.current_scroll_anchor.set(entry.scroll_anchor);
        }

        if let Some(file) = document.file() {
            crate::visits::record_visit(file);
        }
        app_state.initialize_tabs(document, zoom_level);
        app_state.content_full_width.set(content_full_width);

        // Apply initial sidebar settings from params (including the roots)
        {
            let mut sidebar = app_state.sidebar.write();
            sidebar.roots =
                crate::roots::Roots::new(crate::bookmarks::BOOKMARKS.read().places(), temps);
            sidebar.pinned = sidebar_pinned;
            sidebar.width = sidebar_width;
            sidebar.show_all_files = sidebar_show_all_files;
        }

        // Apply initial zoom levels from params (already normalized in window::settings)
        {
            app_state.sidebar.write().zoom_level = sidebar_zoom_level;
            app_state.zoom_level.set(zoom_level);
        }

        for file in initial_files {
            app_state.open_file(file);
        }

        let metrics = crate::window::metrics::capture_window_metrics(&window().window);
        *app_state.position.write() = LogicalPosition::new(metrics.position.x, metrics.position.y);
        *app_state.size.write() = LogicalSize::new(metrics.size.width, metrics.size.height);

        // Register this window in MAIN_WINDOWS list for cross-window access.
        // This enables fire-and-forget window creation (no need to await new_window()).
        crate::window::register_main_window(std::rc::Rc::downgrade(&window()));

        // Register this window's state for cross-window access
        crate::window::register_window_state(window().id(), app_state);

        app_state
    });

    crate::hooks::viewer_window::use_native_chrome(state.current_theme);

    use_hook(move || AppState::acknowledge_tab_transfer(transferred_from));

    use_future(|| async {
        loop {
            crate::ipc::main_thread_wanted().await;
        }
    });

    // Track drag-and-drop hover state
    let mut is_dragging = use_signal(|| false);

    // Initialize JavaScript main module (theme listeners, etc.)
    use_hook(|| {
        spawn(async move {
            let _ = document::eval(&format!(
                r#"
                (async () => {{
                    try {{
                        const {{ init }} = await import("{main_script}");
                        init();
                    }} catch (error) {{
                        console.error("Failed to load main module:", error);
                    }}
                }})();
                "#,
                main_script = main_script_url()
            ))
            .await;
        });
    });

    // Setup search handlers at App level (window-wide feature)
    use_search_handler(state);

    // Toggle for keyboard shortcut help overlay (which-key style)
    let shortcut_overlay_visibility = use_signal(|| ShortcutOverlayVisibility::Hidden);

    // Set up keybinding engine (keyboard shortcut processing)
    setup_keybinding_engine(state, shortcut_overlay_visibility);

    // The mouse's side buttons, which reach the history through the page.
    setup_mouse_navigation(state);
    wheel_zoom::setup_wheel_zoom(state);

    // Handle window events
    use_wry_event_handler(move |event, target| {
        let _ = target;

        match event {
            TaoEvent::WindowEvent {
                event: WindowEvent::Resized(size),
                window_id,
                ..
            } => {
                let window = window();
                if window_id == &window.id() {
                    sync_window_metrics(
                        state,
                        None,
                        Some(size.to_logical::<u32>(window.scale_factor())),
                    );
                }
            }
            TaoEvent::WindowEvent {
                event: WindowEvent::Moved(position),
                window_id,
                ..
            } => {
                let window = window();
                if window_id == &window.id() {
                    sync_window_metrics(
                        state,
                        Some(position.to_logical::<i32>(window.scale_factor())),
                        None,
                    );
                }
            }

            TaoEvent::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if window_id == &window().id() => {
                crate::ipc::report_window_closed(*window_id);
            }
            _ => {}
        }
    });

    setup_window_listeners(state);

    full_screen::use_full_screen(state);
    use_reading_layout(state);
    let distraction_free = use_memo(move || *state.distraction_free_full_screen.read());
    let cursor_hide_delay = use_memo(move || {
        let _ = state.config_revision.read();
        if *state.distraction_free_full_screen.read() && !state.has_overlays() {
            crate::config::CONFIG
                .read()
                .reading
                .full_screen
                .cursor_hide_delay_ms()
        } else {
            0
        }
    });

    // Answer any launch that is holding its socket open for this window.
    setup_ready_reporter();

    // Move the reader where a client outside the process asked.
    setup_goto_listener();

    // Tell it what the reader has selected when it asks.
    setup_selection_listener();

    // Draw it a picture of a block, or of what the reader sees, when asked.
    setup_capture_listener();

    // Tell a client that asked to follow this window how it reads now. The
    // reads inside are what subscribe the effect.
    use_effect(move || {
        crate::ipc::report_window_state(window().id());
    });

    // Keep the window title on the document being read
    use_effect(move || {
        let title =
            crate::utils::window_title::generate_window_title(&state.document.read().content);
        window().set_title(&title);
    });

    // Save state and close child windows when this window closes
    use_drop(move || {
        let window_id = window().id();

        // Before the key is forgotten, or there is nothing left to name.
        crate::ipc::report_window_closed(window_id);

        // Unregister this window's state from the global mapping
        crate::window::unregister_window_state(window_id);

        // The other way a document is left: the history keeps the place so
        // that opening it again opens where the reader was.
        let mut state = state;
        state.keep_reading_position();
        crate::visits::save_visits();

        // Save last used state from this window to disk for next app launch
        PersistedState::from(&state).save();

        // Close child windows
        crate::window::close_child_windows_for_parent(window_id);
    });

    // Hover state for overlay sidebars is stored in AppState
    // so that dispatcher.rs (keybinding focus actions) can access it.
    let mut left_hover_active = state.left_hover_active;
    // Generation counter for auto-hide timer cancellation
    let mut left_hide_gen = use_signal(|| 0u32);
    // Track whether mouse is physically inside the overlay wrapper.
    // Used by on_resize_change to decide whether to start a hide timer:
    // if mouse is inside, onmouseleave will handle hiding naturally.
    let mut left_mouse_inside = use_signal(|| false);

    /// Grace before a peeking panel retracts.
    ///
    /// Long enough for two things, not one. The specification's 240ms covers
    /// the gap between the rail and the panel, which the pointer crosses in a
    /// moment; leaving the panel is not that — the pointer goes to the
    /// document, or off the window, or back again a second later, and a panel
    /// that closed the instant it was left would have to be asked for again
    /// every time. It shuts when the reader has plainly moved on.
    const OVERLAY_HIDE_DELAY_MS: u64 = 700;

    /// Put the peeking panel away once the grace has passed, unless something
    /// asks for it again first.
    ///
    /// Every read here peeks. This is called from an effect, and a signal read
    /// inside one subscribes the effect to it — reading the generation and then
    /// writing it would wake the effect with its own write, forever, spawning a
    /// timer each time round.
    fn retract_after_grace(mut hide_gen: Signal<u32>, mut hover_active: Signal<bool>) {
        let generation = *hide_gen.peek() + 1;
        hide_gen.set(generation);
        spawn(async move {
            tokio::time::sleep(tokio::time::Duration::from_millis(OVERLAY_HIDE_DELAY_MS)).await;
            if *hide_gen.peek() == generation {
                hover_active.set(false);
            }
        });
    }

    // A menu the panel opened holds the peek open while it is up, because the
    // pointer has to leave the panel to use it. When it closes somewhere else
    // entirely, no further mouse event is coming to send the panel back, so
    // its closing is what does.
    let menu_open = use_memo(move || state.sidebar_context_menu.read().is_some());
    use_effect(move || {
        if !menu_open() && !*left_mouse_inside.peek() {
            retract_after_grace(left_hide_gen, left_hover_active);
        }
    });

    // The width has the last word on what is drawn beside the document. The
    // panel's own choice is untouched by it, so widening the window brings a
    // panel back exactly as it was left; a panel folded with Cmd+B stays
    // folded, because that was intent rather than a consequence of width.
    let chrome = use_memo(move || state.visible_chrome());
    let rail_visible = use_memo(move || chrome().rail);
    let left_pinned = state.sidebar.read().pinned && chrome().panel;

    let focused_panel = *state.focused_panel.read();
    let focused_context = focused_panel.key_context();
    let shortcut_help_columns = if !matches!(
        *shortcut_overlay_visibility.read(),
        ShortcutOverlayVisibility::Hidden
    ) {
        split_shortcut_help_columns(
            build_shortcut_help_items(focused_context),
            state.size.read().width,
        )
    } else {
        Vec::new()
    };

    rsx! {
        div {
            class: "app-container",
            "data-cursor-hide-delay-ms": cursor_hide_delay().to_string(),
            class: if distraction_free() { "distraction-free" },
            class: if is_dragging() { "drag-over" },
            ondragover: move |evt| {
                evt.prevent_default();
                is_dragging.set(true);
            },
            ondragleave: move |evt| {
                evt.prevent_default();
                is_dragging.set(false);
            },
            // The pointer leaving the window is the reader leaving, and a
            // peeking panel has to go with them. Nothing else can say so: the
            // panel's own `onmouseleave` never fires for a pointer that left
            // by way of the rail, and a window that is not focused gets no
            // mouse events at all — so the panel would still be out when the
            // reader came back to a window they had put away.
            onmouseleave: move |evt: Event<MouseData>| {
                if evt.data().held_buttons().contains(dioxus::html::input_data::MouseButton::Primary) {
                    return;
                }
                if state.sidebar_context_menu.read().is_some() {
                    return;
                }
                left_mouse_inside.set(false);
                retract_after_grace(left_hide_gen, left_hover_active);
            },
            ondrop: move |evt| {
                evt.prevent_default();
                is_dragging.set(false);

                spawn(async move {
                    handle_dropped_files(evt, state).await;
                });
            },

            div {
                class: "window-bar title-bar",
                hidden: distraction_free(),
                // The open documents start where the page does, so the bar
                // follows the panel's width while the panel stands beside it.
                class: if left_pinned { "over-panel" },
                style: "--panel-span: {state.sidebar.read().width}px;",
                onmousedown: move |event| drag_window(&event),
                ondoubleclick: move |_| toggle_maximized(),
                WindowBrand {}
                crate::components::tabs::TabBar {
                    hidden: distraction_free(),
                }
                WindowButtons {}
            }

            div {
                class: "reader-workspace",
                id: "reader-workspace",
                role: "tabpanel",
                "aria-labelledby": format!("document-tab-{}", state.tabs.read().active),

            // The rail is here whenever the window can spare the room for it. It
            // is what switches the panel's faces and, because it is visible
            // and exists for the purpose, it is also what the pointer can
            // safely aim at to bring the panel back.
            if rail_visible() {
                crate::components::sidebar::rail::Rail {
                    on_peek: move |face| {
                        // Resting on a glyph, or clicking it, brings that
                        // face over the document. A panel that is being held stays as it
                        // was: what is held was chosen, and a pointer passing
                        // over the rail is not a choice — it would rewrite the
                        // reader's own with nothing but a hover.
                        if !left_pinned && !distraction_free() {
                            state.turn_to_face(face);
                            left_hover_active.set(true);
                            left_hide_gen.set(left_hide_gen() + 1);
                        }
                    },
                }
            }

            // Left sidebar: pinned → flex layout, unpinned → overlay with animation
            if left_pinned {
                // Pinned: the panel stands beside the document. The rail is
                // what pins and unpins it, so there is no control inside.
                Sidebar {}
            }

            div {
                class: "main-area",
                class: if distraction_free() { "distraction-free" },
                class: if distraction_free() && *state.search_open.read() { "full-screen-search" },
                Header {},
                Content {},
            }

            // Overlay wrappers (rendered when unpinned, animated via .visible class)
            if !left_pinned && !distraction_free() {
                div {
                    class: "sidebar-overlay-wrapper left",
                    // Stand beside the rail rather than over it: the marks
                    // that peeked the panel out are the ones that switch its
                    // faces and send it back, so they have to stay visible.
                    class: if rail_visible() { "beside-rail" },
                    class: if left_hover_active() { "visible" },
                    onmouseenter: move |_| {
                        left_mouse_inside.set(true);
                        left_hide_gen.set(left_hide_gen() + 1);
                    },
                    onmouseleave: move |evt| {
                        left_mouse_inside.set(false);
                        // Don't auto-hide while mouse button is held (e.g., resize drag)
                        if evt.data().held_buttons().contains(dioxus::html::input_data::MouseButton::Primary) {
                            return;
                        }
                        // A menu opened from a row is drawn at the window's
                        // root rather than inside the panel, so the pointer
                        // moving onto it leaves the panel. It is still the
                        // panel being used: retracting it here would take the
                        // menu's subject away mid-click.
                        if state.sidebar_context_menu.read().is_some() {
                            return;
                        }
                        retract_after_grace(left_hide_gen, left_hover_active);
                    },
                    Sidebar {
                        on_resize_change: move |resizing: bool| {
                            if resizing {
                                // Cancel any pending hide timer
                                left_hide_gen.set(left_hide_gen() + 1);
                            } else if !left_mouse_inside() {
                                // Resize ended with mouse outside: start hide timer
                                retract_after_grace(left_hide_gen, left_hover_active);
                            }
                            // Resize ended with mouse inside: do nothing,
                            // onmouseleave will handle hiding when mouse leaves.
                        },
                    }
                }
            }

            // End reader workspace.
            }

            // Drag and drop overlay
            if is_dragging() {
                DragDropOverlay {}
            }

            if !matches!(
                *shortcut_overlay_visibility.read(),
                ShortcutOverlayVisibility::Hidden
            ) {
                ShortcutHelpOverlay {
                    columns: shortcut_help_columns,
                    is_closing: matches!(
                        *shortcut_overlay_visibility.read(),
                        ShortcutOverlayVisibility::Closing
                    ),
                    on_close: move |_| close_shortcut_overlay(shortcut_overlay_visibility),
                }
            }

            // Content context menu (rendered at App level to prevent FileViewer re-renders)
            if let Some(menu_state) = CONTENT_CONTEXT_MENU.read().as_ref() {
                ContentContextMenu {
                    menu: menu_state.clone(),
                    on_close: move |_| {
                        close_context_menu();
                        crate::keybindings::dispatcher::content_cursor_eval("clearCursorDeferred");
                    },
                }
            }

            // A highlight's card, at the root like the menus: it stands over
            // the page beside the highlight, and a redraw of the page must
            // not take it (and the note being written) away.
            crate::components::highlight_card::HighlightCardHost {}

            // Left-sidebar file-tree context menu (rendered at the app-container
            // root, outside the watcher-keyed file tree, so refresh-driven
            // remounts of the tree can no longer unmount an open menu).
            SidebarContextMenuHost {}

            // The palette sits above everything, including the panel: it is
            // opened over whatever is being read and closes back onto it.
            // Mounted only while open, so it always opens on a clear query.
            if *state.palette_open.read() {
                crate::components::palette::Palette {}
            }
        }
    }
}

fn use_reading_layout(state: AppState) {
    let previous = use_hook(|| Rc::new(std::cell::RefCell::new(None)));
    use_effect(move || {
        let _ = state.config_revision.read();
        let full_screen = *state.distraction_free_full_screen.read();
        let layout = (
            full_screen,
            state.content_uses_full_width(),
            *state.search_open.read(),
            state.document.read().file().map(PathBuf::from),
            if full_screen {
                crate::config::CONFIG
                    .read()
                    .reading
                    .full_screen
                    .css_declarations()
            } else {
                String::new()
            },
        );
        let before = previous.replace(Some(layout.clone()));
        let changed = before.as_ref().is_some_and(|before| before != &layout);
        let same_document =
            before.as_ref().is_some_and(|before| before.3 == layout.3) && layout.3.is_some();
        let restore = if changed && same_document {
            let anchor = *state.current_scroll_anchor.peek();
            let anchor = serde_json::to_string(&anchor).unwrap_or_else(|_| "null".to_string());
            format!("window.QuietMark?.scroll?.toAnchor?.({anchor});")
        } else {
            String::new()
        };
        document::eval(&format!(
            "{restore}window.QuietMark?.readingPosition?.refresh?.();"
        ));
    });
}

fn sync_window_metrics(
    mut state: AppState,
    position: Option<LogicalPosition<i32>>,
    size: Option<LogicalSize<u32>>,
) {
    if let Some(position) = position {
        *state.position.write() = position;
    }
    if let Some(size) = size {
        *state.size.write() = size;
    }
}
