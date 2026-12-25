use quietmark_keybindings::{action_for_key, Action, Modifiers};

#[test]
fn f11_toggles_full_screen_from_the_document_and_from_the_search_field() {
    for in_search_field in [false, true] {
        assert_eq!(
            action_for_key("F11", Modifiers::empty(), in_search_field),
            Some(Action::WindowToggleDistractionFreeFullScreen)
        );
    }
}

#[test]
fn escape_cancels_only_on_its_own() {
    assert_eq!(
        action_for_key("Escape", Modifiers::empty(), false),
        Some(Action::Cancel)
    );
    assert_eq!(action_for_key("Escape", Modifiers::CONTROL, false), None);
}
