//! English interface text shared by native components and menus.
use std::{borrow::Cow, collections::BTreeMap, sync::LazyLock};

static STRINGS: LazyLock<BTreeMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../strings/ui.json")).expect("valid English interface text")
});

/// Format placeholders once, without interpreting text supplied as an argument.
pub(crate) fn message(key: &str, args: &[(&str, String)]) -> Cow<'static, str> {
    let Some(template) = STRINGS.get(key) else {
        return Cow::Owned(key.to_owned());
    };
    if args.is_empty() {
        return Cow::Borrowed(template);
    }
    let mut result = String::with_capacity(template.len());
    let mut rest = template.as_str();
    while let Some(start) = rest.find("%{") {
        result.push_str(&rest[..start]);
        let tail = &rest[start + 2..];
        let Some(end) = tail.find('}') else {
            result.push_str(&rest[start..]);
            return Cow::Owned(result);
        };
        let name = &tail[..end];
        if let Some((_, value)) = args.iter().find(|(key, _)| *key == name) {
            result.push_str(value);
        } else {
            result.push_str(&rest[start..start + end + 3]);
        }
        rest = &tail[end + 1..];
    }
    result.push_str(rest);
    Cow::Owned(result)
}

macro_rules! t {
    ($key:expr $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::text::message(&$key, &[$((stringify!($name), ($value).to_string())),*])
    };
}
pub(crate) use t;

pub(crate) fn plural(key: &str, count: usize) -> String {
    let form = if count == 1 { "one" } else { "other" };
    t!(format!("{key}.{form}"), count = count).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arguments_are_not_expanded_again() {
        assert_eq!(
            t!("app.reading_time.read", minutes = "%{minutes}"),
            "%{minutes} min read"
        );
        assert_eq!(t!("app.reading_time.read"), "%{minutes} min read");
        assert_eq!(message("unknown.key", &[]), "unknown.key");
        assert_eq!(
            t!(
                "context_menu.copy_path_with_range",
                start = "%{end}",
                end = "42"
            ),
            "Copy Path with Range (%{end}-42)"
        );
    }
    #[test]
    fn english_plural_forms() {
        assert_eq!(
            plural("preferences.keybindings.presets.changes", 1),
            "1 change from this preset"
        );
        assert_eq!(
            plural("preferences.keybindings.presets.changes", 2),
            "2 changes from this preset"
        );
    }
    /// Every key `source` gives to `t!` or `plural` as a string literal; a
    /// plural key stands for both its forms.
    fn keys_in(source: &str) -> Vec<String> {
        let openings = [("t!(", &[""][..]), ("plural(", &[".one", ".other"])];
        let mut keys = Vec::new();
        for (opening, forms) in openings {
            for (index, _) in source.match_indices(opening) {
                // Preceded by an identifier character, it is another macro
                // or function, such as `format!(` or `assert!(`.
                let preceding = source[..index].chars().next_back();
                if preceding.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                    continue;
                }
                // rustfmt moves a long call's key onto the next line, so the
                // literal may start after whitespace. Anything else — a key
                // built at run time, a definition — is not a literal.
                let Some(rest) = source[index + opening.len()..]
                    .trim_start()
                    .strip_prefix('"')
                else {
                    continue;
                };
                let key = &rest[..rest.find('"').unwrap()];
                keys.extend(forms.iter().map(|form| format!("{key}{form}")));
            }
        }
        keys
    }

    /// [`keys_in`] for every source file under `dir`, with the file each key
    /// was found in.
    fn literal_keys(dir: &std::path::Path, found: &mut Vec<(String, std::path::PathBuf)>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                literal_keys(&path, found);
                continue;
            }
            // This file asks for no key of its own, and its tests write calls
            // that are not meant to be found.
            if path.extension().is_none_or(|ext| ext != "rs") || path.ends_with("src/text.rs") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            found.extend(keys_in(&source).into_iter().map(|key| (key, path.clone())));
        }
    }

    #[test]
    fn the_scan_finds_keys_wherever_rustfmt_puts_them() {
        let source = [
            r#"let a = t!("same.line");"#,
            "let b = t!(\n    \"next.line\",\n    name = value,\n);",
            r#"let c = plural("counted", n);"#,
            r#"let d = format!("not.a.key"); let e = t!(key_at_run_time);"#,
        ]
        .join("\n");
        assert_eq!(
            keys_in(&source),
            ["same.line", "next.line", "counted.one", "counted.other"]
        );
    }

    #[test]
    fn every_key_the_source_asks_for_is_in_english() {
        let english = &*STRINGS;
        let mut used = Vec::new();
        literal_keys(
            std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
            &mut used,
        );
        let unknown: Vec<_> = used
            .iter()
            .filter(|(key, _)| !english.contains_key(key))
            .collect();
        assert!(
            unknown.is_empty(),
            "keys missing from English: {unknown:#?}"
        );
    }
}
