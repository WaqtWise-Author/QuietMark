use crate::text::t;
use dioxus::prelude::*;

use crate::components::icon::{Icon, IconName};
use crate::state::{AppState, Unreadable};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// How often the page looks whether its file can be read again.
const LOOK_AGAIN: Duration = Duration::from_millis(500);

/// Wait until `file`, which could not be read because of `reason`, can be.
///
/// Looked at rather than watched: the folder may be gone along with the file,
/// or the drive, and then there is nothing to watch.
async fn readable_again(file: &Path, reason: &Unreadable) {
    let mut tried = None;
    loop {
        tokio::time::sleep(LOOK_AGAIN).await;
        let now = tokio::fs::metadata(file)
            .await
            .ok()
            .map(|found| (found.modified().ok(), found.len()));
        // A file held by another program looks no different once it is let go.
        let held = matches!(reason, Unreadable::Other(_));
        if !held && (now.is_none() || now == tried) {
            continue;
        }
        tried = now;
        if tokio::fs::read_to_string(file).await.is_ok() {
            return;
        }
    }
}

/// The page is marked with the file it stands for, which the ready reporter
/// tells apart from an error page left over from another file.
#[component]
pub fn FileErrorView(
    filename: String,
    file: ReadSignal<PathBuf>,
    reason: ReadSignal<Unreadable>,
) -> Element {
    let mut state = use_context::<AppState>();
    // A program that saves by replacing the file takes it away for a moment,
    // and a drive can be plugged back in: the document comes back by itself.
    use_resource(move || {
        let (file, reason) = (file(), reason());
        async move {
            readable_again(&file, &reason).await;
            state.reload_document();
        }
    });
    let path = file.read().to_string_lossy().into_owned();
    let reason = reason();
    let hint = match &reason {
        Unreadable::Missing => t!("file_error.missing").to_string(),
        Unreadable::NotText => t!("file_error.not_text").to_string(),
        Unreadable::Other(error) => t!("file_error.other", error = error).to_string(),
    };
    rsx! {
        div {
            class: "file-error",
            "data-quietmark-loaded": path,
            div { class: "file-error-icon", Icon { name: IconName::AlertTriangle, size: 40 } }
            h1 { class: "file-error-title", {t!("file_error.title").to_string()} }
            p { class: "file-error-filename", "{filename}" }
            p { class: "file-error-reason", "{hint}" }
            p { class: "file-error-waiting", {t!("file_error.waiting").to_string()} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_file_that_comes_back_is_noticed() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("gone/a.md");
        let waiting = readable_again(&file, &Unreadable::Missing);
        tokio::pin!(waiting);

        let soon = tokio::time::timeout(LOOK_AGAIN * 2, &mut waiting).await;
        assert!(soon.is_err(), "there is no file yet");

        std::fs::create_dir(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "# back").unwrap();
        tokio::time::timeout(LOOK_AGAIN * 4, waiting)
            .await
            .expect("the file is back");
    }

    #[tokio::test]
    async fn a_file_that_is_not_text_is_noticed_once_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.md");
        std::fs::write(&file, [0xff, 0xfe, 0x00]).unwrap();
        let waiting = readable_again(&file, &Unreadable::NotText);
        tokio::pin!(waiting);

        let soon = tokio::time::timeout(LOOK_AGAIN * 2, &mut waiting).await;
        assert!(soon.is_err(), "it is still not text");

        std::fs::write(&file, "# text now").unwrap();
        tokio::time::timeout(LOOK_AGAIN * 4, waiting)
            .await
            .expect("the file is text");
    }
}
