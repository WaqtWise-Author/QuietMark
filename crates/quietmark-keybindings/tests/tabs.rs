use quietmark_keybindings::Action;
use std::str::FromStr;

#[test]
fn tab_commands_keep_stable_ids_and_are_available_to_the_palette() {
    for (action, id) in [
        (Action::TabClose, "tab.close"),
        (Action::TabNext, "tab.next"),
        (Action::TabPrevious, "tab.previous"),
        (Action::TabDetach, "tab.detach"),
    ] {
        assert_eq!(Action::from_str(id).unwrap(), action);
        assert_eq!(action.to_string(), id);
        assert!(quietmark_keybindings::COMMAND_ACTIONS.contains(&action));
    }
    // Existing shortcut files keep their action identity.
    assert_eq!(
        Action::from_str("window.new_document").unwrap(),
        Action::WindowNewDocument
    );
    assert_eq!(Action::WindowNewDocument.command_label(), Some("New Tab"));
}
