use std::path::Path;

pub fn reveal_in_finder(path: impl AsRef<Path>) {
    let path = path.as_ref();

    {
        // On other platforms, just open the parent directory
        if let Some(parent) = path.parent() {
            if let Err(e) = open::that(parent) {
                tracing::error!(%e, ?parent, "Failed to open parent directory");
            }
        }
    }
}

pub fn open_directory_in_finder(path: impl AsRef<Path>) {
    let path = path.as_ref();

    {
        if let Err(e) = open::that(path) {
            tracing::error!(%e, ?path, "Failed to open directory");
        }
    }
}
