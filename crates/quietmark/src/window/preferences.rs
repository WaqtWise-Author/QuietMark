//! The preferences window.
//!
//! Preferences are a short errand — change a thing, close it again — while a
//! tab is where a document lives for as long as you are reading it. Giving
//! the errand a document's lifetime is what left a settings tab sitting open
//! for days, so it gets a window of its own instead: opened from the menu or
//! `⌘,`, focused if already open, and gone when closed.
//!
//! The window carries no `AppState`. What the "Current Settings" sliders need
//! from the window that opened them travels here as a [`PreferencesSnapshot`],
//! taken at open time; what they change travels back as an event
//! ([`crate::events::SET_SIDEBAR_ZOOM_IN_WINDOW`] and its content-zoom
//! counterpart).

use crate::text::t;
use dioxus::desktop::tao::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use dioxus::desktop::tao::event::{Event as TaoEvent, WindowEvent};
use dioxus::desktop::tao::window::WindowId;
use dioxus::desktop::{use_wry_event_handler, window, Config, WindowBuilder};
use dioxus::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::sync::LazyLock;
use std::time::Duration;

use crate::assets::{main_head, with_asset_protocol};
use crate::components::preferences_window::{PreferencesWindow, PreferencesWindowProps};
use crate::events::PREFERENCES_ASKED_FOR;
use crate::theme::Theme;
use crate::utils::data_store::{app_data_file, JsonFile};

use super::child::{
    adopt_child_window, create_and_register_child_window, try_focus_or_mark_pending,
};
use super::index::build_preferences_window_index;
use super::preferences_geometry::{
    centered_axis, flush_pending, PreferencesSize, MIN_HEIGHT, MIN_WIDTH,
};

/// There is only ever one preferences window, so it needs no generated key.
const PREFERENCES_CHILD_ID: &str = "preferences";

fn size_file() -> &'static JsonFile<PreferencesSize> {
    static FILE: LazyLock<JsonFile<PreferencesSize>> =
        LazyLock::new(|| JsonFile::at(app_data_file("preferences-window.json")));
    &FILE
}

fn save_size(size: PreferencesSize) -> bool {
    match size_file().save(&size) {
        Ok(()) => true,
        Err(error) => {
            tracing::warn!(%error, "Could not remember Preferences window size");
            false
        }
    }
}

/// Get the Windows work area for the monitor at its physical center.
/// Use the full monitor bounds only if the native query fails.
fn work_area(
    origin: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    let point = POINT {
        x: origin.x.saturating_add((size.width / 2) as i32),
        y: origin.y.saturating_add((size.height / 2) as i32),
    };
    // SAFETY: POINT is passed by value; MONITORINFO has the required size and
    // the mutable pointer remains valid for the duration of GetMonitorInfoW.
    unsafe {
        let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if !monitor.is_null() && GetMonitorInfoW(monitor, &mut info) != 0 {
            let area = info.rcWork;
            if area.right > area.left && area.bottom > area.top {
                return (
                    PhysicalPosition::new(area.left, area.top),
                    PhysicalSize::new(
                        (area.right - area.left) as u32,
                        (area.bottom - area.top) as u32,
                    ),
                );
            }
        }
    }
    (origin, size)
}

/// Remember user resizing, not position. A separate file prevents reader-state
/// saves or config autosave from overwriting the preferences geometry.
pub(crate) fn use_remember_size() {
    let initial = use_hook(|| {
        let desktop = window();
        let size = desktop
            .window
            .inner_size()
            .to_logical::<u32>(desktop.window.scale_factor());
        PreferencesSize {
            width: size.width,
            height: size.height,
        }
    });
    let pending = use_hook(|| Rc::new(Cell::new(None::<PreferencesSize>)));
    let latest = use_hook(move || Rc::new(Cell::new(initial)));
    let scale = use_hook(|| Rc::new(Cell::new(window().window.scale_factor())));
    let resize_pending = pending.clone();
    let resize_latest = latest.clone();
    use_wry_event_handler(move |event, _| {
        if let TaoEvent::WindowEvent {
            event: WindowEvent::Resized(size),
            window_id,
            ..
        } = event
        {
            let desktop = window();
            if *window_id == desktop.id() {
                let current_scale = desktop.window.scale_factor();
                let logical = size.to_logical::<u32>(current_scale);
                let value = PreferencesSize {
                    width: logical.width,
                    height: logical.height,
                };
                if scale.replace(current_scale) != current_scale {
                    // A monitor-DPI transition is not an intentional resize.
                    resize_latest.set(value);
                    return;
                }
                // Ignore minimized/invalid dimensions; no write when merely opened.
                if value.valid() && value != resize_latest.get() {
                    resize_latest.set(value);
                    resize_pending.set(Some(value));
                }
            }
        }
    });
    let background = pending.clone();
    use_future(move || {
        let background = background.clone();
        async move {
            loop {
                tokio::time::sleep(Duration::from_millis(400)).await;
                // Retain failed writes and retry at the next tick.
                flush_pending(&background, save_size);
            }
        }
    });
    use_drop(move || {
        // One final bounded retry on close. A persistent disk error is logged.
        if !flush_pending(&pending, save_size) {
            flush_pending(&pending, save_size);
        }
    });
}

/// What the preferences window knows about the window that opened it.
///
/// Only the values the "Current Settings" section reports back — everything
/// else it edits is the configuration, which it reads for itself.
#[derive(Debug, Clone, PartialEq)]
pub struct PreferencesSnapshot {
    /// The window these settings act on, so changes can be sent back to it.
    pub window_id: WindowId,
    pub sidebar_zoom_level: f64,
    pub content_zoom_level: f64,
}

/// Open the preferences window, or focus it if it is already open and make it
/// this window's.
pub fn open_or_focus_preferences_window(snapshot: PreferencesSnapshot, theme: Theme) {
    let parent_id = window().id();

    if try_focus_or_mark_pending(PREFERENCES_CHILD_ID, parent_id) {
        let dom = VirtualDom::new_with_props(
            PreferencesWindow,
            PreferencesWindowProps { snapshot, theme },
        );
        let parent = window();
        let monitor = parent
            .window
            .current_monitor()
            .or_else(|| parent.window.primary_monitor());
        let saved = size_file().load_or_default();
        let saved = if saved.valid() {
            saved
        } else {
            PreferencesSize::default()
        };
        let fitted = monitor.as_ref().map_or(saved, |m| {
            let (_, available) = work_area(
                PhysicalPosition::new(m.position().x, m.position().y),
                m.size(),
            );
            let display = available.to_logical::<u32>(m.scale_factor());
            saved.fitted(display.width, display.height)
        });
        let mut builder = WindowBuilder::new()
            .with_title(t!("preferences.window_title"))
            .with_theme(Some(super::native_theme(theme)))
            .with_inner_size(LogicalSize::new(fitted.width, fitted.height))
            .with_min_inner_size(LogicalSize::new(
                MIN_WIDTH.min(fitted.width),
                MIN_HEIGHT.min(fitted.height),
            ))
            .with_maximizable(false);
        if let Some(m) = monitor.as_ref() {
            // Pick the correct monitor at creation, then center using the actual
            // outer dimensions (including the Windows caption and resize frame).
            let (position, size) = work_area(
                PhysicalPosition::new(m.position().x, m.position().y),
                m.size(),
            );
            let width = (fitted.width as f64 * m.scale_factor()).round() as u32;
            let height = (fitted.height as f64 * m.scale_factor()).round() as u32;
            builder = builder.with_position(PhysicalPosition::new(
                centered_axis(position.x, size.width, width),
                centered_axis(position.y, size.height, height),
            ));
        }
        let config = with_asset_protocol(Config::new())
            .with_menu(None)
            .with_window(super::icon::apply_app_icon(super::chrome::borderless(
                builder,
            )))
            .with_on_window(move |window, _| {
                if let Some(m) = monitor.as_ref() {
                    let (position, size) = work_area(
                        PhysicalPosition::new(m.position().x, m.position().y),
                        m.size(),
                    );
                    let outer = window.outer_size();
                    window.set_outer_position(PhysicalPosition::new(
                        centered_axis(position.x, size.width, outer.width),
                        centered_axis(position.y, size.height, outer.height),
                    ));
                }
            })
            .with_custom_head(main_head())
            .with_custom_index(build_preferences_window_index(theme));

        // Detached, because the click that asks for preferences also closes
        // the menu it was asked from: a task owned by that menu's scope is
        // dropped with it, before the window is ever made.
        crate::utils::task::spawn_detached(create_and_register_child_window(
            PREFERENCES_CHILD_ID.to_string(),
            dom,
            config,
            parent_id,
        ));
    } else {
        adopt_child_window(PREFERENCES_CHILD_ID, parent_id);
        let _ = PREFERENCES_ASKED_FOR.send((snapshot, theme));
    }
}
