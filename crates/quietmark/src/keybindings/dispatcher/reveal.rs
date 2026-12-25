//! The page's own scrolling, and the block a right click landed on.

use dioxus::document;

use super::*;

pub(super) fn scroll_eval(method: &'static str) {
    spawn_detached(async move {
        let js = format!("window.QuietMark.scroll.{method}();");
        if let Err(error) = document::eval(&js).await {
            tracing::debug!(%method, %error, "Scroll eval failed");
        }
    });
}

pub(crate) fn content_cursor_eval(method: &'static str) {
    spawn_detached(async move {
        let js = format!("window.QuietMark.contentCursor.{method}()");
        if let Err(error) = document::eval(&js).await {
            tracing::debug!(%method, %error, "Content cursor eval failed");
        }
    });
}
