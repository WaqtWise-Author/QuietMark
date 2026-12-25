use quietmark_keybindings::{action_for_key, Action, Modifiers};

/// Tab and Alt are left to Windows and to focus traversal; switching document
/// tabs is the one exception.
#[test]
fn tab_switches_documents_only_with_ctrl() {
    let ctrl = Modifiers::CONTROL;
    for (modifiers, action) in [
        (ctrl, Some(Action::TabNext)),
        (ctrl | Modifiers::SHIFT, Some(Action::TabPrevious)),
        (Modifiers::empty(), None),
        (Modifiers::SHIFT, None),
        (Modifiers::ALT, None),
        (ctrl | Modifiers::ALT, None),
    ] {
        assert_eq!(action_for_key("Tab", modifiers, false), action);
    }
}
