//! Native Windows full screen. Tao saves and restores the window's placement,
//! including whether it was maximized; the application keeps its normal bounds
//! separately so closing in full screen never saves monitor-sized preferences.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::desktop::tao::window::Fullscreen;
use dioxus::desktop::window;
use dioxus::prelude::*;

use crate::state::{AppState, Position, Size};

#[derive(Clone)]
pub(super) struct WindowedPlacement {
    pub position: Position,
    pub size: Size,
    previous_full_screen: Option<Fullscreen>,
}

pub(super) fn use_full_screen(mut state: AppState) -> Rc<RefCell<Option<WindowedPlacement>>> {
    let restore = use_hook(|| Rc::new(RefCell::new(None::<WindowedPlacement>)));
    let saved = restore.clone();
    use_effect(move || {
        let desktop = window();
        if *state.distraction_free_full_screen.read() {
            if saved.borrow().is_none() {
                let metrics = crate::window::metrics::capture_window_metrics(&desktop.window);
                *saved.borrow_mut() = Some(WindowedPlacement {
                    position: metrics.position,
                    size: metrics.size,
                    previous_full_screen: desktop.window.fullscreen(),
                });
                desktop.window.set_fullscreen(Some(Fullscreen::Borderless(
                    desktop.window.current_monitor(),
                )));
                super::close_context_menu();
                let _ = document::eval("window.QuietMark?.contentCursor?.clearCursor?.();");
            }
        } else {
            let previous = saved.borrow_mut().take();
            if let Some(previous) = previous {
                desktop.window.set_fullscreen(previous.previous_full_screen);
            }
        }
    });
    use_effect(move || {
        if state.document.read().is_empty() {
            state.exit_distraction_free_full_screen();
        }
    });
    restore
}
