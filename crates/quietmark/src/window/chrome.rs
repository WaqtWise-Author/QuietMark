//! Windows drawn without the system's title bar.
//!
//! The interface draws its own: the name, the open documents and the window
//! buttons share one line (`components::window_bar`). What the system still
//! owns is everything a reader expects of the frame — the shadow, the
//! resizable edges, snapping, and not covering the taskbar when maximized.

use dioxus::desktop::WindowBuilder;

/// Take the system's title bar off, and keep the rest of the frame.
pub fn borderless(builder: WindowBuilder) -> WindowBuilder {
    let builder = builder.with_decorations(false);
    // The shadow brings the side and bottom resize borders with it; the top
    // edge lies under the page and is answered for by `window_bar`.
    // WINDOWS-ONLY-BEGIN
    use dioxus::desktop::tao::platform::windows::WindowBuilderExtWindows;
    let builder = builder.with_undecorated_shadow(true);
    // WINDOWS-ONLY-END
    builder
}
