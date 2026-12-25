use keyboard_types::Modifiers;

use crate::Action;

/// Every shortcut that works in a reading window, written as the menus show it.
const WINDOW: &[(&str, Action)] = &[
    ("ArrowDown", Action::ScrollDown),
    ("ArrowUp", Action::ScrollUp),
    ("PageDown", Action::ScrollPageDown),
    ("PageUp", Action::ScrollPageUp),
    ("Home", Action::ScrollTop),
    ("End", Action::ScrollBottom),
    ("Ctrl+Tab", Action::TabNext),
    ("Ctrl+Shift+Tab", Action::TabPrevious),
    ("Ctrl+F", Action::SearchOpen),
    ("Ctrl+P", Action::FilePrint),
    ("Ctrl+O", Action::FileOpen),
    ("F11", Action::WindowToggleDistractionFreeFullScreen),
    ("Escape", Action::Cancel),
];

/// What the keys do while the search field is being typed in.
const SEARCH_FIELD: &[(&str, Action)] = &[
    ("Enter", Action::SearchNext),
    ("Shift+Enter", Action::SearchPrev),
    ("Escape", Action::SearchClear),
];

/// The action a key press runs, if it is a shortcut.
///
/// `key` is the browser's name for the key (`event.key`). Letters match in
/// either case, so Caps Lock does not turn a shortcut off; Shift counts only
/// where it was held.
///
/// In the search field a key on its own is what is being typed, so only the
/// field's own keys and the shortcuts nobody types with answer there.
pub fn action_for_key(key: &str, modifiers: Modifiers, in_search_field: bool) -> Option<Action> {
    let find = |shortcuts: &[(&str, Action)]| {
        shortcuts
            .iter()
            .find(|(shortcut, _)| is_pressed(shortcut, key, modifiers))
            .map(|(_, action)| *action)
    };
    if in_search_field {
        if let Some(action) = find(SEARCH_FIELD) {
            return Some(action);
        }
        if modifiers.is_empty() && key != "F11" {
            return None;
        }
    }
    find(WINDOW)
}

/// Whether holding the key down asks for `action` again and again: moving
/// through the page, the tabs or the search results. Anything else held would
/// open a second dialog, or flash in and out.
pub fn repeats_while_held(action: Action) -> bool {
    matches!(
        action,
        Action::ScrollDown
            | Action::ScrollUp
            | Action::ScrollPageDown
            | Action::ScrollPageUp
            | Action::ScrollTop
            | Action::ScrollBottom
            | Action::TabNext
            | Action::TabPrevious
            | Action::SearchNext
            | Action::SearchPrev
    )
}

/// The key that runs `action`, as a menu item shows it.
pub fn shortcut_hint(action: Action) -> Option<&'static str> {
    WINDOW
        .iter()
        .find(|(_, bound)| *bound == action)
        .map(|(shortcut, _)| *shortcut)
}

fn is_pressed(shortcut: &str, key: &str, modifiers: Modifiers) -> bool {
    let (held, name) = shortcut.rsplit_once('+').unwrap_or(("", shortcut));
    let wanted = held
        .split('+')
        .fold(Modifiers::empty(), |wanted, modifier| match modifier {
            "Ctrl" => wanted | Modifiers::CONTROL,
            "Shift" => wanted | Modifiers::SHIFT,
            _ => wanted,
        });
    wanted == modifiers && name.eq_ignore_ascii_case(key)
}
