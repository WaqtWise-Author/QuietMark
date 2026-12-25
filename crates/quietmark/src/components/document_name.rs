//! A document's name, as every list of documents draws it.

use dioxus::prelude::*;
use std::path::{Path, PathBuf};

/// `samples/README.md`, with the folder set a step quieter than the file.
///
/// The folder is only there to tell two documents of one name apart; at the
/// same weight as the name it reads as part of it, and the eye has to take the
/// whole string apart to find what it came for.
#[component]
pub fn DocumentName(path: PathBuf) -> Element {
    let (folder, name) = crate::utils::paths::split_name(&path);

    // Two Arabic names side by side read as one phrase, from the right, which
    // puts the file before its folder. Each is then a part of its own.
    if reads_from_the_right(&folder) || reads_from_the_right(&name) {
        return rsx! {
            span {
                class: "name-parts",
                if let Some(folder) = folder.strip_suffix('/') {
                    span { class: "name-part document-folder", dir: "auto", "{folder}" }
                    span { class: "document-folder", "/" }
                }
                FileNameParts { name }
            }
        };
    }

    rsx! {
        if !folder.is_empty() {
            span { class: "document-folder", "{folder}" }
        }
        "{name}"
    }
}

/// The name of one file or folder, for a label that cuts what does not fit.
///
/// A name in Arabic starts at its right, where a label written from the left
/// cuts it. It is drawn so that its end is what goes, as with any other name.
#[component]
pub fn FileName(name: String) -> Element {
    if reads_from_the_right(&name) {
        return rsx! {
            span { class: "name-parts", FileNameParts { name } }
        };
    }
    rsx! { "{name}" }
}

/// The name, and its extension apart from it: `.md` stays at the right, where
/// it is on every other row.
#[component]
fn FileNameParts(name: String) -> Element {
    let (stem, extension) = split_extension(&name);
    rsx! {
        span { class: "name-part", dir: "auto", "{stem}" }
        if !extension.is_empty() {
            span { "{extension}" }
        }
    }
}

/// A Markdown file's name and its extension with the dot; any other name whole,
/// a folder's included.
fn split_extension(name: &str) -> (&str, &str) {
    match Path::new(name).file_stem().and_then(|stem| stem.to_str()) {
        Some(stem) if crate::utils::file::is_markdown_file(name) => name.split_at(stem.len()),
        _ => (name, ""),
    }
}

/// Whether the first letter of `text` belongs to a script written from right
/// to left: Hebrew, Arabic and the ones encoded with them.
fn reads_from_the_right(text: &str) -> bool {
    text.chars()
        .find(|letter| letter.is_alphabetic())
        .is_some_and(|letter| {
            matches!(letter, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFF}')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arabic_name_is_told_by_its_first_letter() {
        assert!(reads_from_the_right("ملف.md"));
        assert!(reads_from_the_right("2026 - تقرير Q3.md"));
        assert!(!reads_from_the_right("README ملف.md"));
        assert!(!reads_from_the_right("2026.md"));
        assert!(!reads_from_the_right(""));
    }

    #[test]
    fn only_a_document_gives_up_its_extension() {
        assert_eq!(split_extension("ملف.md"), ("ملف", ".md"));
        assert_eq!(split_extension("ملف.1.markdown"), ("ملف.1", ".markdown"));
        assert_eq!(split_extension("مجلد 1.2"), ("مجلد 1.2", ""));
    }
}
