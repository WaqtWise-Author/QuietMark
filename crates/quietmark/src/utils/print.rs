//! Printing the document in the current window.
//!
//! What paper needs (hiding the app chrome, fitting Mermaid diagrams and
//! images into an A4 page, etc.) lives in the renderer's `@media print`
//! stylesheet (`frontend/style/print.css`). The renderer also shows the page
//! in the light theme while the print dialog is open (`printDocument` in
//! `frontend/src/theme-switch.ts`), so that printed output is light whatever
//! the reading theme.

use dioxus::document;

/// Open the print dialog once the document has been drawn for paper.
pub fn print_window() {
    let _ = document::eval("window.QuietMark?.print?.document();");
}
