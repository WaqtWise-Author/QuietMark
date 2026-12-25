//! Exercise the real Preferences zoom listener with Dioxus and Tokio broadcast.
use dioxus::prelude::*;
use std::time::Duration;

fn app() -> Element {
    let zoom = use_signal(|| 1.0);
    let reader = use_memo(|| 1);
    crate::current_zoom_hook::use_current_content_zoom(reader, zoom);
    rsx! { output { "{zoom}" } }
}

#[tokio::test(flavor = "current_thread")]
async fn open_preferences_tracks_its_reader_and_ignores_other_windows() {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    // Poll the hook so its subscription is live before sending a change.
    let _ = tokio::time::timeout(Duration::from_millis(10), dom.wait_for_work()).await;
    crate::events::CONTENT_ZOOM_CHANGED.send((2, 4.0)).unwrap();
    let _ = tokio::time::timeout(Duration::from_millis(10), dom.wait_for_work()).await;
    dom.render_immediate_to_vec();
    assert!(dioxus_ssr::render(&dom).contains(">1</output>"));
    crate::events::CONTENT_ZOOM_CHANGED.send((1, 1.3)).unwrap();
    tokio::time::timeout(Duration::from_secs(1), dom.wait_for_work())
        .await
        .unwrap();
    dom.render_immediate_to_vec();
    let html = dioxus_ssr::render(&dom);
    assert!(
        html.contains(">1.3</output>"),
        "actual rendered zoom: {html}"
    );
    // Notifications never turn into commands or edits of configuration.
    crate::events::CONTENT_ZOOM_CHANGED.send((1, 1.3)).unwrap();
    assert!(
        tokio::time::timeout(Duration::from_millis(10), dom.wait_for_work())
            .await
            .is_err()
    );
}
