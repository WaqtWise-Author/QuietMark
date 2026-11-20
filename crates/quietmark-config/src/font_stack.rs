use crate::FontFamilyChoice;

pub(crate) fn font_stack(font_family: FontFamilyChoice, custom: &str) -> Option<String> {
    match font_family {
        FontFamilyChoice::Sans => None,
        FontFamilyChoice::Serif => {
            Some(r#""Palatino Linotype", Georgia, serif, "Segoe UI Emoji""#.to_string())
        }
        FontFamilyChoice::Mono => Some(r#"Consolas, "Courier New", monospace"#.to_string()),
        FontFamilyChoice::Custom => {
            let custom = custom.trim();
            is_safe_font_family(custom).then(|| custom.to_string())
        }
    }
}

/// Whether `value` is a `font-family` list that stays a value.
///
/// The declarations are embedded in a `style` attribute in the app and in a
/// `<style>` element by `quietmark page`, so a value that could end the
/// declaration (`;`), the rule (`{`, `}`), the element (`<`, `>`) or escape a
/// character (`\`) is refused outright rather than repaired. So is a value
/// that is not a family list at all (an empty entry, a name starting with a
/// digit): substituted through `var()` it would invalidate the declaration,
/// and the text would fall back to the interface's face rather than the
/// stylesheet's.
fn is_safe_font_family(value: &str) -> bool {
    split_family_list(value).is_some_and(|families| families.into_iter().all(is_family_name))
}

/// The entries of a comma-separated list, commas inside quotes kept, or
/// `None` when a quote is left open.
fn split_family_list(value: &str) -> Option<Vec<&str>> {
    let mut families = Vec::new();
    let mut open_quote: Option<char> = None;
    let mut start = 0;
    for (index, c) in value.char_indices() {
        match (open_quote, c) {
            (Some(quote), c) if c == quote => open_quote = None,
            (None, '"' | '\'') => open_quote = Some(c),
            (None, ',') => {
                families.push(&value[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    families.push(&value[start..]);
    open_quote.is_none().then_some(families)
}

/// One entry of the list: a quoted name, or unquoted identifiers.
fn is_family_name(family: &str) -> bool {
    let family = family.trim();
    match family.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let inner = &family[1..];
            inner.strip_suffix(quote).is_some_and(|name| {
                !name.is_empty()
                    && name.chars().all(|c| {
                        c != quote
                            && (c.is_alphanumeric()
                                || matches!(c, ' ' | '_' | ',' | '-' | '.' | '+' | '"' | '\''))
                    })
            })
        }
        Some(_) => family.split_whitespace().all(is_identifier),
        None => false,
    }
}

/// A CSS identifier as a family name may use one, short of escapes.
fn is_identifier(word: &str) -> bool {
    const CSS_WIDE_KEYWORDS: [&str; 6] = [
        "inherit",
        "initial",
        "unset",
        "revert",
        "revert-layer",
        "default",
    ];
    let body = word.strip_prefix('-').unwrap_or(word);
    let starts_well = body
        .chars()
        .next()
        .is_some_and(|c| c == '-' || c == '_' || c.is_alphabetic());
    starts_well
        && word
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        && !CSS_WIDE_KEYWORDS
            .iter()
            .any(|keyword| word.eq_ignore_ascii_case(keyword))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TypographyConfig;

    fn with_custom(value: &str) -> TypographyConfig {
        TypographyConfig {
            font_family: FontFamilyChoice::Custom,
            custom_font_family: value.to_string(),
            ..TypographyConfig::default()
        }
    }

    #[test]
    fn preset_stacks_are_safe() {
        for family in [
            FontFamilyChoice::Sans,
            FontFamilyChoice::Serif,
            FontFamilyChoice::Mono,
        ] {
            if let Some(stack) = font_stack(family, "") {
                assert!(is_safe_font_family(&stack));
            }
        }
    }

    #[test]
    fn a_custom_face_is_accepted_when_it_stays_a_value() {
        for value in [
            r#""Georgia", serif"#,
            "'M+ 1p', sans-serif",
            "Source_Sans-Pro",
            r#""Times New Roman", serif"#,
            r#""It's", serif"#,
        ] {
            assert_eq!(with_custom(value).font_stack().as_deref(), Some(value));
        }
    }

    #[test]
    fn a_custom_face_is_trimmed() {
        assert_eq!(
            with_custom("  Georgia  ").font_stack().as_deref(),
            Some("Georgia")
        );
    }

    #[test]
    fn a_custom_face_that_could_leave_its_declaration_is_refused() {
        for value in [
            "",
            "   ",
            "serif; color: red",
            "serif } body { display: none",
            "serif</style><script>alert(1)</script>",
            r"\73 erif",
            r#""Unclosed, serif"#,
            "serif !important",
            "url(x)",
        ] {
            let config = with_custom(value);
            assert_eq!(config.font_stack(), None, "{value:?}");
            assert!(
                config
                    .css_declarations()
                    .ends_with(" --reading-font-family: initial;"),
                "{value:?}"
            );
        }
    }

    #[test]
    fn a_custom_face_that_is_not_a_font_family_list_is_refused() {
        // Each of these would invalidate the whole declaration, which then
        // falls back to the interface's face rather than the stylesheet's.
        for value in [
            ",",
            "Georgia,",
            "serif,,sans-serif",
            "123",
            "-1a",
            "M+ 1p",
            "Georgia.Pro",
            r#""Times New Roman" Serif"#,
            "inherit",
            "Georgia, initial",
        ] {
            assert_eq!(with_custom(value).font_stack(), None, "{value:?}");
        }
    }

    #[test]
    fn a_custom_value_is_ignored_unless_custom_is_chosen() {
        let config = TypographyConfig {
            custom_font_family: "Georgia".to_string(),
            ..TypographyConfig::default()
        };
        assert_eq!(config.font_stack(), None);
    }
}
