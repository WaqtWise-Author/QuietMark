use dioxus::desktop::tao::dpi::{LogicalPosition, LogicalSize};
use dioxus::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

use crate::components::sidebar::context_menu::SidebarContextMenuData;
use crate::config::DEFAULT_ZOOM_LEVEL;
use crate::highlights::card::OpenCard;
use crate::highlights::{Highlight, HighlightId, HighlightPlace};
use crate::markdown::{HeadingInfo, ReadingProfile};
use crate::pinned_search::PinnedSearchId;
use crate::scroll_anchor::ScrollAnchor;
use crate::theme::Theme;

mod document;
mod focused_panel;
mod full_screen;
mod layout;
mod sidebar;
pub(crate) mod sidebar_cursor;
mod tabs;
mod zoom;

pub use document::{Document, DocumentContent, Unreadable};
pub use focused_panel::*;
pub use sidebar::{Face, Group, PanelRow, Sidebar, TreeRow};

/// Information about a single search match.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchMatch {
    /// 0-based index of this match
    pub index: usize,
    /// The matched text itself
    pub text: String,
    /// Surrounding context including the match
    pub context: String,
    /// Start position of match within context (byte index)
    pub context_start: usize,
    /// End position of match within context (byte index)
    pub context_end: usize,
}

/// Per-window application state.
///
/// # Copy Semantics
///
/// This struct implements `Copy` because all fields are `Signal<T>`, which are cheap to copy
/// (they contain only Arc pointers internally). This allows passing `AppState` to closures
/// and async blocks without explicit `.clone()` calls, making the code cleaner.
///
/// **This aligns with Dioxus design philosophy**: `Signal<T>` is intentionally `Copy` to enable
/// ergonomic state passing in reactive UIs. Wrapping `Signal` fields in a `Copy` struct is the
/// recommended pattern in Dioxus applications.
///
/// # Why Per-field Signals?
///
/// We use per-field `Signal<T>` instead of `Signal<AppState>` for fine-grained reactivity:
/// - Changing `current_theme` doesn't trigger re-renders in components that only watch `document`
/// - Different components can update different fields concurrently without conflicts
/// - Components subscribe only to the fields they need (e.g., Header watches theme, Content watches the document)
///
/// If we used `Signal<AppState>`, any field change would trigger re-renders in ALL components
/// that access the state, causing unnecessary performance overhead.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppState {
    /// The active tab's document, projected for the viewer and existing tools.
    pub document: Signal<Document>,
    pub tabs: Signal<crate::tabs::Tabs>,
    pub detaching_tabs: Signal<Vec<crate::tabs::TabId>>,
    pub current_theme: Signal<Theme>,
    pub zoom_level: Signal<f64>,
    /// Whether the content area ignores the markdown body's max-width and fills the pane.
    pub content_full_width: Signal<bool>,
    /// Temporary native full screen; never written to session preferences.
    pub distraction_free_full_screen: Signal<bool>,
    pub sidebar: Signal<Sidebar>,
    /// Headings of the document being read, drawn as the contents gutter
    /// beside it.
    pub headings: Signal<Vec<HeadingInfo>>,
    pub position: Signal<LogicalPosition<i32>>,
    pub size: Signal<LogicalSize<u32>>,
    /// Bumped whenever `config.json` changes.
    ///
    /// The configuration lives behind a plain lock rather than a signal, so
    /// nothing subscribes to it. Anything derived from it reads this instead,
    /// which is what makes a saved preference redraw the window that is
    /// looking at it.
    pub config_revision: Signal<u32>,
    /// Whether the contents are held open.
    ///
    /// Resting in the gutter brings the same list out under the pointer; this
    /// is the list asked for by name, which stays out until it is dismissed
    /// and answers to the keyboard while it does. It is also the only way to
    /// the headings at a width that folded the gutter away.
    pub contents_open: Signal<bool>,
    /// The heading ID the keys are on while Contents is held open. An ID
    /// remains stable when the displayed heading depth changes.
    pub contents_cursor: Signal<Option<String>>,
    /// What is typed into the palette, and which row the keys act on.
    ///
    /// Here rather than inside the palette, because the keys that move through
    /// it are bindings like any other: they are dispatched from outside the
    /// component, so what they move has to be reachable from there. Reset when
    /// the palette opens.
    pub palette_query: Signal<String>,
    pub palette_cursor: Signal<Option<usize>>,
    /// How many rows the palette is showing, written by the palette each time
    /// it draws. The keys need it to know where the list ends.
    pub palette_rows: Signal<usize>,
    /// Whether the palette is showing.
    ///
    /// It is the quickest window on the history — open, return, back to the
    /// last document — so it is per-window state and never persisted.
    pub palette_open: Signal<bool>,
    // Search state (not persisted, managed via JavaScript for IME compatibility)
    pub search_open: Signal<bool>,
    pub search_match_count: Signal<usize>,
    pub search_current_index: Signal<usize>,
    /// Initial search text to populate when the find field opens
    pub search_initial_text: Signal<Option<String>>,
    /// Monotonic counter bumped on every open-search request, so the search
    /// input is (re)focused even when the bar is already open.
    pub search_focus_request: Signal<u64>,
    /// Current search query string
    pub search_query: Signal<Option<String>>,
    /// All search matches with context
    pub search_matches: Signal<Vec<SearchMatch>>,
    /// Pinned search matches by ID
    pub pinned_matches: Signal<HashMap<PinnedSearchId, Vec<SearchMatch>>>,
    /// The reader's highlights on the document shown, as kept.
    pub highlights: Signal<Vec<Highlight>>,
    /// Where the page found each of [`Self::highlights`], as it last said.
    /// A highlight it has not reported on yet has no entry.
    pub highlight_places: Signal<HashMap<HighlightId, HighlightPlace>>,
    /// The highlight whose card is open over the page, if any.
    pub highlight_card: Signal<Option<OpenCard>>,
    /// How many times a card was asked for: the page answers where a
    /// highlight is some time later, and an answer to an earlier ask must not
    /// replace the card asked for since.
    pub highlight_card_asks: Signal<u64>,
    /// Pending scroll position to restore after navigation (for back/forward).
    /// When Some, FileViewer will scroll to this position instead of resetting to top.
    pub pending_scroll_anchor: Signal<Option<ScrollAnchor>>,
    /// Heading id to scroll to once the next document has rendered, from a
    /// link such as `other.md#section`. Takes precedence over
    /// `pending_scroll_anchor`.
    pub pending_scroll_fragment: Signal<Option<String>>,
    /// Current scroll position of the content area.
    /// Updated by scroll events, used to save position before back/forward navigation.
    pub current_scroll_anchor: Signal<ScrollAnchor>,
    /// Whether the bottom of the document is in view, which the anchor
    /// cannot say: the block at the top of the view stops advancing once the
    /// last screen is reached.
    pub scrolled_to_end: Signal<bool>,
    /// Reload trigger counter. Incrementing this forces FileViewer to re-read the file
    /// from disk without going through the use_memo PartialEq gate in content.rs.
    /// Used by manual reload (header button, context menu) and file watcher.
    pub reload_trigger: Signal<usize>,
    /// Which panel currently has keyboard focus (for context-aware keybindings).
    pub focused_panel: Signal<FocusedPanel>,
    /// Where the keyboard is in the panel: the row it is on, in whichever
    /// face is showing.
    ///
    /// A row rather than a position, because the faces are all lists of the
    /// same thing — a document, or a folder — and a row survives the
    /// list being rebuilt under it, which a position does not. See
    /// [`PanelRow`] for why it is not simply a path.
    pub panel_cursor: Signal<Option<PanelRow>>,
    /// Whether the left sidebar overlay is currently shown (hover/focus triggered).
    /// Transient UI state — not persisted.
    pub left_hover_active: Signal<bool>,
    /// Left-sidebar file-tree context menu state (position, target, window list).
    ///
    /// Held here — not in a tree node — so watcher-driven remounts of the file
    /// tree cannot unmount an open menu. Rendered once at the app-container root
    /// by `SidebarContextMenuHost`. Transient UI state — not persisted.
    pub sidebar_context_menu: Signal<Option<SidebarContextMenuData>>,
    /// Monotonic counter that remounts the file tree on file-system changes or
    /// manual reload. Lives in `AppState` (rather than a local `FileExplorer`
    /// signal) so the hoisted context menu's "Reload" action can trigger a
    /// refresh from outside the tree subtree. Transient UI state — not persisted.
    pub sidebar_refresh_counter: Signal<u32>,
    /// Bumped when this window records a visit.
    ///
    /// The history itself lives outside Dioxus (`crate::visits::VISITS`) and
    /// announces itself over a broadcast, which every window hears — including
    /// this one, one poll of the runtime later. The lists in *this* window
    /// read this signal instead, so what the window did shows in the same
    /// frame as the document it did it to.
    pub visits_revision: Signal<u32>,
    /// The immutable source behind the page. `None` while no Markdown is shown.
    pub rendered_source: Signal<Option<crate::state::RenderedSource>>,
    /// What the document on screen asks a reader to read, block by block.
    /// Set and cleared with `rendered_source`.
    pub reading_profile: Signal<Option<Arc<ReadingProfile>>>,
}

impl AppState {
    /// Complete Markdown snapshot for the active document, including frontmatter.
    /// Matching paths prevent copying the old tab while a new one is loading.
    pub fn document_content_to_copy(&self) -> Option<std::sync::Arc<str>> {
        let document = self.document.read();
        if document.is_empty() {
            return None;
        }
        self.rendered_source
            .read()
            .as_ref()
            .filter(|source| document.file() == Some(source.path.as_path()))
            .map(|source| source.source.clone())
    }

    /// Create a new AppState with the specified theme.
    /// Used when creating windows with specific initial state.
    pub fn new(theme: Theme) -> Self {
        Self {
            document: Signal::new(Document::default()),
            tabs: Signal::new(crate::tabs::Tabs::new(
                Document::default(),
                DEFAULT_ZOOM_LEVEL,
            )),
            detaching_tabs: Signal::new(Vec::new()),
            current_theme: Signal::new(crate::theme::fixed_theme(theme)),
            zoom_level: Signal::new(DEFAULT_ZOOM_LEVEL),
            content_full_width: Signal::new(false),
            distraction_free_full_screen: Signal::new(false),
            sidebar: Signal::new(Sidebar::default()),
            headings: Signal::new(Vec::new()),
            position: Signal::new(Default::default()),
            size: Signal::new(Default::default()),
            // Search state
            config_revision: Signal::new(0),
            contents_open: Signal::new(false),
            contents_cursor: Signal::new(None),
            palette_query: Signal::new(String::new()),
            palette_cursor: Signal::new(None),
            palette_rows: Signal::new(0),
            palette_open: Signal::new(false),
            search_open: Signal::new(false),
            search_match_count: Signal::new(0),
            search_current_index: Signal::new(0),
            search_initial_text: Signal::new(None),
            search_focus_request: Signal::new(0),
            search_query: Signal::new(None),
            search_matches: Signal::new(Vec::new()),
            pinned_matches: Signal::new(HashMap::new()),
            highlights: Signal::new(Vec::new()),
            highlight_places: Signal::new(HashMap::new()),
            highlight_card: Signal::new(None),
            highlight_card_asks: Signal::new(0),
            pending_scroll_anchor: Signal::new(None),
            pending_scroll_fragment: Signal::new(None),
            current_scroll_anchor: Signal::new(ScrollAnchor::TOP),
            scrolled_to_end: Signal::new(false),
            reload_trigger: Signal::new(0),
            focused_panel: Signal::new(FocusedPanel::Content),
            panel_cursor: Signal::new(None),
            left_hover_active: Signal::new(false),
            sidebar_context_menu: Signal::new(None),
            sidebar_refresh_counter: Signal::new(0),
            visits_revision: Signal::new(0),
            rendered_source: Signal::new(None),
            reading_profile: Signal::new(None),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new(Theme::default())
    }
}

impl AppState {
    /// One shared list for the Contents ruler, rows and keyboard navigation.
    /// Keep the original document headings untouched for other reader tools.
    pub fn contents_headings(&self) -> Vec<HeadingInfo> {
        let _ = self.config_revision.read();
        let full_screen = *self.distraction_free_full_screen.read();
        let max_level = crate::config::CONFIG
            .read()
            .reading
            .full_screen
            .contents_max_heading_level(full_screen);
        visible_contents_headings(&self.headings.read(), max_level)
    }

    /// Hold the contents open, or let them go.
    ///
    /// The cursor starts nowhere: the list marks the heading being read on its
    /// own, and a cursor placed on top of that mark before a key has been
    /// pressed would only be a second mark saying the same thing.
    pub fn toggle_contents(&mut self) {
        if *self.contents_open.read() {
            self.close_contents();
        } else {
            self.contents_open.set(true);
            self.contents_cursor.set(None);
        }
    }

    /// Let the palette go.
    pub fn close_palette(&mut self) {
        self.palette_open.set(false);
    }

    /// Let the contents go, and the keys in them with it.
    pub fn close_contents(&mut self) {
        self.contents_open.set(false);
        self.contents_cursor.set(None);
    }

    /// Toggle the palette.
    ///
    /// Every opening starts empty, with the cursor on the row "take me back"
    /// means: the palette is a gesture, and a gesture that remembered the last
    /// one would have to be read before it could be trusted.
    pub fn toggle_palette(&mut self) {
        let open = !*self.palette_open.read();
        if open {
            self.palette_query.set(String::new());
            self.palette_cursor.set(None);
        }
        self.palette_open.set(open);
    }

    /// Toggle the find field in the header
    ///
    /// Unmounting HeaderFind clears temporary results. Explicitly pinned
    /// searches remain available through Contents.
    pub fn toggle_search(&mut self) {
        if self.document.read().is_empty() {
            return;
        }
        let new_state = !*self.search_open.read();
        self.search_open.set(new_state);
    }

    /// End the search: the field goes, and the temporary highlights go with
    /// it.
    ///
    /// What was pinned stays. It is not this search any more, it is a mark on
    /// the document, and the contents beside the page is where it lives.
    pub fn close_search(&mut self) {
        self.search_open.set(false);
    }

    /// Put away everything that is over the document, and give the keyboard
    /// back to the page.
    ///
    /// What Escape means, in one place: the engine used to spell this out as
    /// a list of signals, which meant every overlay added since had to be
    /// remembered there as well as where it lives.
    pub fn dismiss_overlays(&mut self) {
        self.focus_content();
        self.close_palette();
        self.close_contents();
        self.close_search();
        // Closing the card is what keeps its note: see `HighlightCard`. One
        // still being asked of the page is put away with it.
        self.highlight_card.set(None);
        *self.highlight_card_asks.write() += 1;
    }

    /// Update full search results from JavaScript callback (includes match details)
    pub fn update_search_results_full(
        &mut self,
        query: Option<String>,
        count: usize,
        current: usize,
        matches: Vec<SearchMatch>,
    ) {
        self.search_query.set(query);
        self.search_match_count.set(count);
        self.search_current_index.set(current);
        self.search_matches.set(matches);
    }

    /// Open the find field and populate it with the given text
    pub fn open_search_with_text(&mut self, text: Option<String>) {
        // Nothing to search: the welcome page is a list of documents, and the
        // palette is what searches that.
        if self.document.read().is_empty() {
            return;
        }
        // What the field opens with — a selection, usually.
        self.search_initial_text.set(text);
        // Open the field
        self.search_open.set(true);
        // Request focus even if the bar is already open and the text is
        // unchanged — otherwise no signal changes and the input keeps focus
        // wherever it currently is.
        let next = self.search_focus_request.read().wrapping_add(1);
        self.search_focus_request.set(next);
    }

    /// Update pinned search matches from JavaScript callback
    pub fn update_pinned_matches(&mut self, matches: HashMap<PinnedSearchId, Vec<SearchMatch>>) {
        self.pinned_matches.set(matches);
    }

    /// Close the left-sidebar file-tree context menu.
    pub fn close_sidebar_context_menu(&mut self) {
        self.sidebar_context_menu.set(None);
    }

    /// Force the file tree to remount and re-read the filesystem (manual reload
    /// or file-watcher change).
    ///
    /// The palette's file listings go with it, and so does what the Links
    /// face read out of those files: they are a picture of the same folders
    /// taken earlier, and a reader who has just asked for the tree to be
    /// re-read has asked about those too.
    pub fn bump_sidebar_refresh(&mut self) {
        crate::files::forget();
        crate::backlinks::forget();
        let next = self.sidebar_refresh_counter.read().wrapping_add(1);
        self.sidebar_refresh_counter.set(next);
    }
}

#[cfg(test)]
mod document_clipboard_tests {
    use super::*;
    use crate::state::RenderedSource;

    fn with_state(f: impl FnOnce(AppState)) {
        fn app() -> Element {
            rsx! {}
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || f(AppState::default()));
    }

    #[test]
    fn copy_keeps_the_complete_markdown_snapshot_including_frontmatter_and_line_endings() {
        with_state(|mut state| {
            let text = "---\r\ntitle: كامل\r\n---\r\n# Heading\r\n\r\n**Hello** 🌍\r\n```rust\r\nfn main() {}\r\n```\r\n";
            let path = std::path::PathBuf::from("notes.md");
            state.document.set(Document::new(path.clone()));
            state
                .rendered_source
                .set(Some(RenderedSource::new(path, text)));
            assert_eq!(state.document_content_to_copy().as_deref(), Some(text));
        });
    }

    #[test]
    fn switching_documents_cannot_copy_the_previous_tabs_snapshot() {
        with_state(|mut state| {
            state.document.set(Document::new("second.md"));
            state
                .rendered_source
                .set(Some(RenderedSource::new("first.md".into(), "first")));
            assert!(state.document_content_to_copy().is_none());
            state
                .rendered_source
                .set(Some(RenderedSource::new("second.md".into(), "second")));
            assert_eq!(state.document_content_to_copy().as_deref(), Some("second"));
        });
    }

    #[test]
    fn an_empty_markdown_file_is_still_copyable() {
        with_state(|mut state| {
            state.document.set(Document::new("empty.md"));
            state
                .rendered_source
                .set(Some(RenderedSource::new("empty.md".into(), "")));
            assert_eq!(state.document_content_to_copy().as_deref(), Some(""));
        });
    }

    #[test]
    fn welcome_unreadable_and_loading_documents_have_no_snapshot_to_copy() {
        with_state(|mut state| {
            state
                .rendered_source
                .set(Some(RenderedSource::new("old.md".into(), "old")));
            assert!(state.document_content_to_copy().is_none());
            state.document.set(Document::new("new.md"));
            state.rendered_source.set(None);
            assert!(state.document_content_to_copy().is_none());
            state.document.set(Document {
                content: DocumentContent::FileError("old.md".into(), Unreadable::Missing),
                ..Default::default()
            });
            state
                .rendered_source
                .set(Some(RenderedSource::new("old.md".into(), "old")));
            assert!(state.document_content_to_copy().is_none());
        });
    }
}

/// Derive presentation data without mutating the source outline.
fn visible_contents_headings(headings: &[HeadingInfo], max_level: u32) -> Vec<HeadingInfo> {
    headings
        .iter()
        .filter(|heading| u32::from(heading.level) <= max_level)
        .cloned()
        .collect()
}

#[cfg(test)]
mod contents_depth_tests {
    use super::*;
    use crate::config::FullScreenConfig;

    #[test]
    fn each_depth_is_cumulative_and_normal_mode_keeps_the_full_outline() {
        let headings: Vec<_> = [1, 4, 2, 6, 3, 5, 1]
            .into_iter()
            .enumerate()
            .map(|(index, level)| HeadingInfo {
                level,
                text: format!("Heading {index}"),
                id: format!("heading-{index}"),
            })
            .collect();
        for maximum in 1..=6 {
            let config = FullScreenConfig {
                max_heading_level: maximum,
                ..Default::default()
            };
            let visible =
                visible_contents_headings(&headings, config.contents_max_heading_level(true));
            let expected_ids: &[&str] = match maximum {
                1 => &["heading-0", "heading-6"],
                2 => &["heading-0", "heading-2", "heading-6"],
                3 => &["heading-0", "heading-2", "heading-4", "heading-6"],
                4 => &[
                    "heading-0",
                    "heading-1",
                    "heading-2",
                    "heading-4",
                    "heading-6",
                ],
                5 => &[
                    "heading-0",
                    "heading-1",
                    "heading-2",
                    "heading-4",
                    "heading-5",
                    "heading-6",
                ],
                _ => &[
                    "heading-0",
                    "heading-1",
                    "heading-2",
                    "heading-3",
                    "heading-4",
                    "heading-5",
                    "heading-6",
                ],
            };
            assert_eq!(
                visible.iter().map(|h| h.id.as_str()).collect::<Vec<_>>(),
                expected_ids
            );
            assert_eq!(
                visible_contents_headings(&headings, config.contents_max_heading_level(false)),
                headings
            );
        }
        assert!(visible_contents_headings(&headings[1..2], 1).is_empty());
        assert!(visible_contents_headings(&[], 6).is_empty());
        assert_eq!(headings.len(), 7);
    }
}
