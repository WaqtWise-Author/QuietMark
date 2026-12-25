use crate::events::CONTENT_ZOOM_CHANGED;
use dioxus::desktop::tao::window::WindowId;
use dioxus::prelude::*;

/// Reflect the opener's current zoom without editing defaults or sending a
/// command back. Lagged subscribers resume at the latest available changes.
pub(super) fn use_current_content_zoom(window_id: Memo<WindowId>, mut current: Signal<f64>) {
    use_future(move || async move {
        let mut changes = CONTENT_ZOOM_CHANGED.subscribe();
        loop {
            match changes.recv().await {
                Ok((target, zoom)) if target == *window_id.peek() => {
                    if *current.peek() != zoom {
                        current.set(zoom);
                    }
                }
                Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            }
        }
    });
}
