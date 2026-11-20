use dioxus::html::HasFileData;
use dioxus::prelude::*;
use std::path::PathBuf;

use crate::state::AppState;

pub(super) async fn handle_dropped_files(evt: Event<DragData>, mut state: AppState) {
    let paths: Vec<PathBuf> = evt.files().into_iter().map(|f| f.path()).collect();

    for path in paths {
        open_dropped_path(path, &mut state);
    }
}

fn open_dropped_path(path: PathBuf, state: &mut AppState) {
    // Resolve dropped paths before opening them
    let resolved_path = match std::fs::canonicalize(&path) {
        Ok(p) => {
            tracing::info!("Resolved path: {:?} -> {:?}", path, p);
            p
        }
        Err(e) => {
            tracing::warn!("Failed to canonicalize path {:?}: {}", path, e);
            path
        }
    };

    if resolved_path.is_dir() {
        tracing::info!("Setting dropped directory as root: {:?}", resolved_path);
        state.add_root(&resolved_path);
        // Bring the tree out so the drop is actually visible; a window too
        // narrow to hold the panel shows it over the document instead.
        state.show_face(crate::state::Face::Places);
    } else {
        tracing::info!("Opening dropped file: {:?}", resolved_path);
        state.open_file(resolved_path);
    }
}
