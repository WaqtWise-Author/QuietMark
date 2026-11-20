//! Native print support for the current window's webview content.
//!
//! Rendering adjustments for paper output (hiding the app chrome, fitting
//! Mermaid diagrams and images into an A4 page, etc.) live in the renderer's
//! `@media print` stylesheet (`frontend/style/print.css`). The renderer is
//! also switched to the light theme while the print dialog is open (see
//! `window.QuietMark.print` in `frontend/src/main.ts`) so printed output is
//! always light regardless of the UI theme.

use std::path::PathBuf;

use dioxus::document;

use super::task::spawn_detached;

/// Open the WebView2 print dialog after preparing the document for paper.
pub fn print_window(file: Option<PathBuf>) {
    spawn_detached(async move {
        let prepare = "window.QuietMark?.print?.draw?.()";

        let mut eval = document::eval(&format!(
            r#"
            (async () => {{
                try {{
                    await {prepare};
                }} catch (e) {{
                    console.error("Print preparation failed:", e);
                }}
                dioxus.send(true);
            }})();
            "#
        ));
        let _ = eval.recv::<bool>().await;

        run_print_dialog(file).await;
    });
}

async fn run_print_dialog(_file: Option<PathBuf>) {
    if let Err(e) = dioxus::desktop::window().webview.print() {
        tracing::warn!("Failed to open print dialog: {e}");
    }
}
