use keyboard_types::{Code, Key, Modifiers};

use crate::bindings::BindingSet;
use crate::shortcut::ShortcutSequence;

/// The modifiers and physical code of a single-chord shortcut.
///
/// This is what a native menu accelerator needs. Returns `None` for
/// multi-chord sequences (e.g. vim `g g`) and for keys with no physical
/// `Code` mapping; in those cases the caller keeps the cosmetic menu hint
/// and lets the keybinding engine handle the shortcut instead.
pub fn single_chord_code(key: &str) -> Option<(Modifiers, Code)> {
    let sequence: ShortcutSequence = key.parse().ok()?;
    let [chord] = sequence.chords.as_slice() else {
        // Only single-chord shortcuts can become native accelerators.
        return None;
    };
    let code = key_to_code(&chord.key)?;
    Some((chord.modifiers, code))
}

pub fn reserved_key_overrides(bindings: &BindingSet) -> Vec<String> {
    reserved_key_overrides_impl(bindings)
}

/// Platform-agnostic core of [`reserved_key_overrides`], extracted so both
/// primary-modifier branches can be unit-tested from any host.
fn reserved_key_overrides_impl(bindings: &BindingSet) -> Vec<String> {
    let primary = { Modifiers::CONTROL };
    let mut letters = std::collections::BTreeSet::new();
    for binding in bindings.clone().into_resolved_bindings() {
        for chord in &binding.sequence.chords {
            if chord.modifiers != primary {
                continue;
            }
            if let Key::Character(ch) = &chord.key {
                let mut chars = ch.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) if c.is_ascii_alphabetic() => {
                        letters.insert(c.to_ascii_lowercase().to_string());
                    }
                    _ => {}
                }
            }
        }
    }
    letters.into_iter().collect()
}

/// Map a logical `Key` to a physical `Code`, or `None` when unmappable.
fn key_to_code(key: &Key) -> Option<Code> {
    let code = match key {
        Key::Character(c) => return char_to_code(c),
        Key::Enter => Code::Enter,
        Key::Escape => Code::Escape,
        Key::Tab => Code::Tab,
        Key::Backspace => Code::Backspace,
        Key::Delete => Code::Delete,
        Key::ArrowUp => Code::ArrowUp,
        Key::ArrowDown => Code::ArrowDown,
        Key::ArrowLeft => Code::ArrowLeft,
        Key::ArrowRight => Code::ArrowRight,
        Key::Home => Code::Home,
        Key::End => Code::End,
        Key::PageUp => Code::PageUp,
        Key::PageDown => Code::PageDown,
        Key::F1 => Code::F1,
        Key::F2 => Code::F2,
        Key::F3 => Code::F3,
        Key::F4 => Code::F4,
        Key::F5 => Code::F5,
        Key::F6 => Code::F6,
        Key::F7 => Code::F7,
        Key::F8 => Code::F8,
        Key::F9 => Code::F9,
        Key::F10 => Code::F10,
        Key::F11 => Code::F11,
        Key::F12 => Code::F12,
        _ => return None,
    };
    Some(code)
}

/// Map a single logical character to a physical `Code`.
///
/// Letters/digits reuse the W3C UI Events code names via `Code`'s `FromStr`
/// (e.g. `"KeyO"`, `"Digit0"`); symbols map explicitly.
fn char_to_code(character: &str) -> Option<Code> {
    let mut chars = character.chars();
    let ch = chars.next()?;
    if chars.next().is_some() {
        // Multi-character logical keys have no single physical code.
        return None;
    }

    match ch {
        'a'..='z' => format!("Key{}", ch.to_ascii_uppercase()).parse().ok(),
        'A'..='Z' => format!("Key{ch}").parse().ok(),
        '0'..='9' => format!("Digit{ch}").parse().ok(),
        '[' => Some(Code::BracketLeft),
        ']' => Some(Code::BracketRight),
        '=' => Some(Code::Equal),
        '-' => Some(Code::Minus),
        '/' => Some(Code::Slash),
        '\\' => Some(Code::Backslash),
        ',' => Some(Code::Comma),
        '.' => Some(Code::Period),
        ';' => Some(Code::Semicolon),
        '\'' => Some(Code::Quote),
        '`' => Some(Code::Backquote),
        ' ' => Some(Code::Space),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::KeyAction;

    const PRIMARY: Modifiers = Modifiers::CONTROL;

    #[test]
    fn cmd_letter_maps_to_primary_key_code() {
        assert_eq!(single_chord_code("Cmd+o"), Some((PRIMARY, Code::KeyO)));
    }

    #[test]
    fn cmd_shift_letter_includes_shift() {
        assert_eq!(
            single_chord_code("Cmd+Shift+o"),
            Some((PRIMARY | Modifiers::SHIFT, Code::KeyO))
        );
    }

    #[test]
    fn symbol_aliases_map_to_codes() {
        assert_eq!(
            single_chord_code("Cmd+BracketLeft"),
            Some((PRIMARY, Code::BracketLeft))
        );
        assert_eq!(single_chord_code("Cmd+Equal"), Some((PRIMARY, Code::Equal)));
        assert_eq!(single_chord_code("Cmd+Minus"), Some((PRIMARY, Code::Minus)));
    }

    #[test]
    fn digit_maps_to_digit_code() {
        assert_eq!(single_chord_code("Cmd+0"), Some((PRIMARY, Code::Digit0)));
    }

    #[test]
    fn no_modifier_named_key() {
        assert_eq!(
            single_chord_code("ArrowDown"),
            Some((Modifiers::empty(), Code::ArrowDown))
        );
    }

    #[test]
    fn multi_chord_sequence_has_no_single_code() {
        assert_eq!(single_chord_code("g g"), None);
    }

    #[test]
    fn invalid_key_returns_none() {
        assert_eq!(single_chord_code("no_such_key"), None);
        assert_eq!(single_chord_code(""), None);
    }

    // -- Reserved-key overrides (config-aware OS-reserved gate) --------------

    #[test]
    fn reserved_overrides_off_macos_include_emacs_ctrl_prefix_letters() {
        let overrides = reserved_key_overrides_impl(&crate::presets::emacs::bindings());
        assert!(overrides.contains(&"x".to_string()));
        assert!(overrides.contains(&"v".to_string()));
        assert!(overrides.contains(&"c".to_string()));
    }

    #[test]
    fn reserved_overrides_default_preset_leave_clipboard_reserved() {
        // The default preset binds none of Q/C/V/X/A with the primary modifier,
        // so on neither platform should those letters be overridden — the
        // interceptor keeps native clipboard/select-all/quit working.
        let bindings = crate::presets::default_bindings();
        {
            let overrides = reserved_key_overrides_impl(&bindings);
            for reserved in ["q", "c", "v", "x", "a"] {
                assert!(
                    !overrides.contains(&reserved.to_string()),
                    "default preset must not override reserved {reserved:?}"
                );
            }
        }
    }

    #[test]
    fn reserved_overrides_ignore_shift_and_alt_variants() {
        // Only bare primary+letter chords count; Shift/Alt variants never trip
        // the interceptor's reserved gate, so they must not be reported.
        let bindings = BindingSet {
            global: vec![
                KeyAction {
                    key: "Ctrl+Shift+x".to_string(),
                    action: "file.open".to_string(),
                },
                KeyAction {
                    key: "Ctrl+Alt+v".to_string(),
                    action: "scroll.page_down".to_string(),
                },
            ],
            ..Default::default()
        };
        assert!(reserved_key_overrides_impl(&bindings).is_empty());
    }
}
