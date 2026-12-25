use quietmark_keybindings::{action_for_key, repeats_while_held, shortcut_hint, Action, Modifiers};

const CTRL: Modifiers = Modifiers::CONTROL;

/// The whole set, and nothing else: a key that is not here does nothing.
#[test]
fn only_the_chosen_shortcuts_run_anything() {
    let named = [
        "ArrowDown",
        "ArrowUp",
        "ArrowLeft",
        "ArrowRight",
        "PageDown",
        "PageUp",
        "Home",
        "End",
        "Tab",
        "Enter",
        "Backspace",
        "Delete",
        "Escape",
        "Insert",
    ];
    let keys: Vec<String> = named
        .iter()
        .map(|key| key.to_string())
        .chain((1..=12).map(|number| format!("F{number}")))
        .chain((' '..='~').map(String::from))
        .collect();

    let mut found = Vec::new();
    for ctrl in [Modifiers::empty(), CTRL] {
        for shift in [Modifiers::empty(), Modifiers::SHIFT] {
            for other in [Modifiers::empty(), Modifiers::ALT, Modifiers::META] {
                let modifiers = ctrl | shift | other;
                for key in &keys {
                    // An upper-case letter is the same key as its lower case.
                    if key.len() == 1 && key.as_bytes()[0].is_ascii_uppercase() {
                        continue;
                    }
                    if action_for_key(key, modifiers, false).is_some() {
                        found.push((key.clone(), modifiers));
                    }
                }
            }
        }
    }

    let plain = Modifiers::empty();
    let expected = [
        ("ArrowDown", plain),
        ("ArrowUp", plain),
        ("PageDown", plain),
        ("PageUp", plain),
        ("Home", plain),
        ("End", plain),
        ("Escape", plain),
        ("F11", plain),
        ("Tab", CTRL),
        ("f", CTRL),
        ("o", CTRL),
        ("p", CTRL),
        ("Tab", CTRL | Modifiers::SHIFT),
    ]
    .map(|(key, modifiers)| (key.to_string(), modifiers));
    assert_eq!(found, expected);
}

#[test]
fn caps_lock_does_not_turn_a_shortcut_off_and_shift_makes_another_key() {
    assert_eq!(action_for_key("F", CTRL, false), Some(Action::SearchOpen));
    assert_eq!(action_for_key("F", CTRL | Modifiers::SHIFT, false), None);
}

#[test]
fn a_menu_item_shows_its_key_only_where_there_is_one() {
    for (action, hint) in [
        (Action::FileOpen, Some("Ctrl+O")),
        (Action::FilePrint, Some("Ctrl+P")),
        (Action::SearchOpen, Some("Ctrl+F")),
        (Action::WindowToggleDistractionFreeFullScreen, Some("F11")),
        (Action::WindowReload, None),
        (Action::SearchNext, None),
        (Action::HistoryBack, None),
    ] {
        assert_eq!(shortcut_hint(action), hint, "{action:?}");
    }
}

/// A key held down asks again and again, which is for moving about only: a
/// dialog or a mode asked for again would open twice or flash.
#[test]
fn only_moving_about_repeats_while_a_key_is_held() {
    let repeats = |key, modifiers| action_for_key(key, modifiers, false).map(repeats_while_held);

    for key in ["ArrowDown", "ArrowUp", "PageDown", "PageUp", "Home", "End"] {
        assert_eq!(repeats(key, Modifiers::empty()), Some(true), "{key}");
    }
    assert_eq!(repeats("Tab", CTRL), Some(true));
    for key in ["p", "o", "f"] {
        assert_eq!(repeats(key, CTRL), Some(false), "{key}");
    }
    for key in ["F11", "Escape"] {
        assert_eq!(repeats(key, Modifiers::empty()), Some(false), "{key}");
    }
}
