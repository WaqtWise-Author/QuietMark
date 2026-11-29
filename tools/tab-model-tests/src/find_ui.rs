//! Compile the production HeaderFind with real Dioxus signals, hooks and SSR.
use dioxus::prelude::*;

fn find_bar(query: Option<&str>, count: usize, current: usize) -> Element {
    use_context_provider(|| {
        let mut state = crate::state::AppState::default();
        state.search_query.set(query.map(str::to_owned));
        state.search_match_count.set(count);
        state.search_current_index.set(current);
        state
    });
    rsx! { crate::components::find::HeaderFind {} }
}

fn empty() -> Element {
    find_bar(None, 0, 0)
}
fn no_results() -> Element {
    find_bar(Some("missing"), 0, 0)
}
fn results() -> Element {
    find_bar(Some("alpha"), 12, 3)
}
fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn fixture(name: &str, html: &str) {
    if let Ok(directory) = std::env::var("QUIETMARK_FIND_FIXTURES") {
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(std::path::Path::new(&directory).join(name), html).unwrap();
    }
}

#[test]
fn find_shows_counts_and_named_keyboard_accessible_controls() {
    let html = render(results);
    fixture("results.html", &html);
    assert!(html.contains("3 / 12"), "{html}");
    for label in [
        "Next result",
        "Previous result",
        "Pin search",
        "Clear search",
        "Close search",
    ] {
        assert!(
            html.contains(&format!("aria-label=\"{label}")),
            "{label}: {html}"
        );
    }
    assert!(html.contains("aria-describedby=\"find-status\""));
    assert!(html.contains("role=\"status\""));
    assert!(html.contains("aria-live=\"polite\""));
    assert!(!html.contains("disabled=true"));
}

#[test]
fn no_results_disables_navigation_and_keeps_pin_available() {
    let html = render(no_results);
    fixture("no-results.html", &html);
    assert!(html.contains("No results"), "{html}");
    assert_eq!(html.matches("disabled=true").count(), 2, "{html}");
    let empty = render(empty);
    fixture("empty.html", &empty);
    assert!(!empty.contains("No results"));
    assert_eq!(empty.matches("disabled=true").count(), 3, "{empty}");
}
