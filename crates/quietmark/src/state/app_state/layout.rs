//! What the window is wide enough to draw beside the document.
//!
//! The rule and its thresholds live in [`crate::hooks::layout_budget`], which
//! is pure and tested against the specification's table. This is where the
//! window's own numbers are collected and handed to it.

use dioxus::prelude::*;

use crate::config::{RecentTrace, CONFIG};
use crate::hooks::layout_budget::{budget, widest_panel, Visible, CARD_GAP};
use crate::state::AppState;

/// The narrowest the panel can be dragged; the stylesheet holds it there too.
const MIN_PANEL_WIDTH: f64 = 200.0;

impl AppState {
    /// How many documents the margin trace names.
    pub fn trace_count(&self) -> usize {
        let _ = self.config_revision.read();
        CONFIG.read().sidebar.recent_trace_count
    }

    /// What fits beside the document right now.
    ///
    /// The width is measured after zoom, because magnifying the page is the
    /// same as narrowing the window.
    ///
    /// Full screen folds all of it, the way a window too narrow for any of it
    /// would, so leaving brings back exactly what the width allows.
    pub fn visible_chrome(&self) -> Visible {
        if *self.distraction_free_full_screen.read() {
            return Visible {
                trace: false,
                panel: false,
                gutter: false,
                rail: false,
            };
        }
        let (width, min_content) = self.width_to_share();
        let panel_width = self.sidebar.read().width;
        budget(width, min_content, panel_width + CARD_GAP)
    }

    /// The window's width as [`budget`] counts it, and the least of it the
    /// document is to keep.
    fn width_to_share(&self) -> (f64, f64) {
        // Subscribes whoever is reading to configuration changes; the value
        // itself says nothing.
        let _ = self.config_revision.read();
        let zoom = *self.zoom_level.read();
        let width = self.size.read().width as f64;
        let effective_width = if zoom > 0.0 { width / zoom } else { width };
        let config = CONFIG.read();
        // CSS rail width grows from 64 to 80px with interface icons.
        let extra_rail = 16.0 * (config.theme.icon_scale() - 1.0);
        (
            effective_width - extra_rail,
            config.sidebar.min_content_width,
        )
    }

    /// `wanted`, as far as the panel can be dragged that wide.
    ///
    /// One dragged past what the window can hold beside the document would
    /// fold under the pointer. A window that cannot hold one at all shows it
    /// over the document, where it may take up to `most`.
    pub fn panel_width_within(&self, wanted: f64, most: f64) -> f64 {
        let (width, min_content) = self.width_to_share();
        let beside = widest_panel(width, min_content) - CARD_GAP;
        let most = if beside >= MIN_PANEL_WIDTH {
            beside.min(most)
        } else {
            most
        };
        wanted.clamp(MIN_PANEL_WIDTH, most.max(MIN_PANEL_WIDTH))
    }

    /// Whether the margin trace is drawn.
    ///
    /// The setting decides first and the margin has the last word. There has
    /// to be one: a window too narrow to keep the document readable has none
    /// to spare, and a document set to the full width has none at all — the
    /// trace would be drawn over the first inch of every line. Neither is a
    /// change to what was chosen, so both are undone by undoing them.
    pub fn trace_visible(&self) -> bool {
        let _ = self.config_revision.read();
        let chosen = match CONFIG.read().sidebar.recent_trace {
            RecentTrace::Never => false,
            RecentTrace::HiddenWhenSidebar => !self.sidebar.read().pinned,
            RecentTrace::Always => true,
        };
        chosen && !self.content_uses_full_width() && self.visible_chrome().trace
    }
}
