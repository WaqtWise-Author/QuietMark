//! Ctrl+wheel uses current content zoom, with feedback of the actual applied value.
use dioxus::document;
use dioxus::prelude::*;

use crate::state::AppState;

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum ZoomDirection {
    In,
    Out,
}

#[derive(serde::Deserialize)]
struct WheelZoomRequest {
    direction: ZoomDirection,
    file: String,
    view: Option<String>,
}

pub(super) fn setup_wheel_zoom(mut state: AppState) {
    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                (async () => {
                    let retries = 0;
                    while (!window.QuietMark?.mouse?.onZoom && retries++ < 200) {
                        await new Promise(resolve => setTimeout(resolve, 50));
                    }
                    if (!window.QuietMark?.mouse?.onZoom) {
                        console.error("Wheel zoom API not available after timeout");
                        return;
                    }
                    window.QuietMark.mouse.onZoom(request => dioxus.send(request));
                })();
            "#,
            );
            while let Ok(request) = eval.recv::<WheelZoomRequest>().await {
                let revision = request
                    .view
                    .as_deref()
                    .and_then(|view| view.split_once(':'))
                    .and_then(|(revision, _)| revision.parse::<usize>().ok());
                if let Some(zoom) = state.apply_view_wheel_zoom(
                    revision,
                    &request.file,
                    matches!(request.direction, ZoomDirection::In),
                ) {
                    let args = serde_json::json!([zoom, request.file, request.view]);
                    let _ =
                        document::eval(&format!("window.QuietMark?.mouse?.showZoom?.(...{args});"))
                            .await;
                }
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_frontend_request_shape_and_rejects_unknown_directions() {
        let request: WheelZoomRequest =
            serde_json::from_str(r#"{"direction":"in","file":"C:\\notes\\عربي.md"}"#).unwrap();
        assert!(matches!(request.direction, ZoomDirection::In));
        assert_eq!(request.file, "C:\\notes\\عربي.md");
        assert!(serde_json::from_str::<WheelZoomRequest>(
            r#"{"direction":"sideways","file":"notes.md"}"#
        )
        .is_err());
    }
}
