use quietmark_keybindings::{action_for_key, Action, Modifiers};

#[test]
fn the_search_field_walks_its_results_and_closes_by_key() {
    for (key, modifiers, action) in [
        ("Enter", Modifiers::empty(), Action::SearchNext),
        ("Enter", Modifiers::SHIFT, Action::SearchPrev),
        ("Escape", Modifiers::empty(), Action::SearchClear),
    ] {
        assert_eq!(action_for_key(key, modifiers, true), Some(action), "{key}");
    }
}

#[test]
fn what_is_typed_in_the_search_field_stays_typing() {
    for key in ["j", " ", "ArrowDown", "ArrowUp", "Home", "End", "PageDown"] {
        assert_eq!(action_for_key(key, Modifiers::empty(), true), None, "{key}");
    }
    assert_eq!(action_for_key("Home", Modifiers::SHIFT, true), None);
}

#[test]
fn shortcuts_with_ctrl_still_answer_from_the_search_field() {
    for (key, action) in [
        ("f", Action::SearchOpen),
        ("p", Action::FilePrint),
        ("o", Action::FileOpen),
        ("Tab", Action::TabNext),
    ] {
        assert_eq!(
            action_for_key(key, Modifiers::CONTROL, true),
            Some(action),
            "{key}"
        );
    }
}

#[test]
fn enter_over_the_document_is_nobodys_shortcut() {
    assert_eq!(action_for_key("Enter", Modifiers::empty(), false), None);
    assert_eq!(action_for_key("Enter", Modifiers::SHIFT, false), None);
}
