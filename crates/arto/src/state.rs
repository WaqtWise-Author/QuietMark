// State module - manages application state

mod rendered_source;
pub use rendered_source::RenderedSource;

mod app_state;
pub(crate) use app_state::sidebar_cursor;
pub use app_state::{
    AppState, Document, DocumentContent, Face, FocusedPanel, Group, PanelRow, SearchMatch, TreeRow,
    Unreadable,
};

mod persistence;
pub use persistence::{PersistedState, Position, Size};
