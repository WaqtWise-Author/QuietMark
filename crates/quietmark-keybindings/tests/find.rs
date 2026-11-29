use quietmark_keybindings::{
    presets, Action, KeyContext, KeyMatchResult, KeybindingEngine, ShortcutSequence,
};

#[test]
fn all_presets_use_enter_for_find_and_leave_tab_for_focus() {
    for bindings in [
        presets::default_bindings(),
        presets::vim::bindings(),
        presets::emacs::bindings(),
    ] {
        for (key, expected) in [
            ("Enter", KeyMatchResult::Matched(Action::SearchNext)),
            ("Shift+Enter", KeyMatchResult::Matched(Action::SearchPrev)),
            ("F3", KeyMatchResult::Matched(Action::SearchNext)),
            ("Shift+F3", KeyMatchResult::Matched(Action::SearchPrev)),
            ("Escape", KeyMatchResult::Matched(Action::SearchClear)),
            ("Tab", KeyMatchResult::NoMatch),
            ("Shift+Tab", KeyMatchResult::NoMatch),
        ] {
            let sequence: ShortcutSequence = key.parse().unwrap();
            let mut engine = KeybindingEngine::new(&bindings);
            assert_eq!(
                engine.process_key(&sequence.chords[0], false, KeyContext::Search),
                expected,
                "Find field: {key}"
            );
        }
        for context in [KeyContext::Content, KeyContext::Sidebar] {
            for (key, action) in [("F3", Action::SearchNext), ("Shift+F3", Action::SearchPrev)] {
                let sequence: ShortcutSequence = key.parse().unwrap();
                let mut engine = KeybindingEngine::new(&bindings);
                assert_eq!(
                    engine.process_key(&sequence.chords[0], false, context),
                    KeyMatchResult::Matched(action),
                    "{context:?}: {key}"
                );
            }
        }
    }
}
