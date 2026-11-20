use quietmark_keybindings::{
    presets, KeyChord, KeyContext, KeyMatchResult, KeybindingEngine, ShortcutSequence,
};

#[test]
fn f11_toggles_distraction_free_full_screen_from_every_preset_and_context() {
    let sequence: ShortcutSequence = "F11".parse().unwrap();
    let key: &KeyChord = &sequence.chords[0];
    for bindings in [
        presets::default_bindings(),
        presets::vim::bindings(),
        presets::emacs::bindings(),
    ] {
        for context in KeyContext::ALL {
            let mut engine = KeybindingEngine::new(&bindings);
            match engine.process_key(key, false, context) {
                KeyMatchResult::Matched(action) => {
                    assert_eq!(
                        action.to_string(),
                        "window.toggle_distraction_free_full_screen"
                    );
                }
                other => panic!("F11 must work in {context:?}, got {other:?}"),
            }
        }
    }
}

#[test]
fn plain_text_in_a_search_field_still_belongs_to_the_field() {
    let sequence: ShortcutSequence = "j".parse().unwrap();
    let mut engine = KeybindingEngine::new(&presets::vim::bindings());
    assert_eq!(
        engine.process_key(&sequence.chords[0], false, KeyContext::Search),
        KeyMatchResult::NoMatch
    );
}
