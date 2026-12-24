use quietmark_keybindings::{presets, Key, KeyAction, KeyContext, Modifiers, ShortcutSequence};

/// Tab and Alt are left to Windows and to focus traversal; switching document
/// tabs is the one exception.
#[test]
fn presets_use_tab_and_alt_only_to_switch_document_tabs() {
    for (name, bindings) in [
        ("default", presets::default_bindings()),
        ("vim", presets::vim::bindings()),
        ("emacs", presets::emacs::bindings()),
    ] {
        let found: Vec<(&str, &str)> = bindings
            .menu_shortcuts
            .iter()
            .chain(&bindings.global)
            .chain(KeyContext::ALL.iter().flat_map(|c| bindings.of(*c)))
            .filter(|binding| uses_tab_or_alt(binding))
            .map(|binding| (binding.key.as_str(), binding.action.as_str()))
            .collect();
        assert_eq!(
            found,
            [("Ctrl+Tab", "tab.next"), ("Ctrl+Shift+Tab", "tab.previous")],
            "{name} preset"
        );
    }
}

fn uses_tab_or_alt(binding: &KeyAction) -> bool {
    let sequence: ShortcutSequence = binding.key.parse().unwrap();
    sequence
        .chords
        .iter()
        .any(|chord| chord.key == Key::Tab || chord.modifiers.contains(Modifiers::ALT))
}
