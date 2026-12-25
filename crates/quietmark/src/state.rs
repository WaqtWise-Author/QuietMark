// State module - manages application state

mod rendered_source;
pub use rendered_source::RenderedSource;

mod app_state;
pub use app_state::{AppState, Document, DocumentContent, Face, Group, SearchMatch, Unreadable};

mod persistence;
pub use persistence::{PersistedState, Position, Size};
