use std::path::{Path, PathBuf};

/// The folder a document sits in, shortened to its home-relative form.
///
/// A file name on its own does not say which of three `README.md`s it is, and
/// an absolute path says it in a form nobody reads: `~/notes` is a place,
/// `/Users/someone/notes` is a string.
pub fn parent_label(path: &Path) -> String {
    let Some(parent) = path.parent() else {
        return String::new();
    };
    let parent = parent.to_string_lossy().to_string();
    match dirs::home_dir() {
        Some(home) => match parent.strip_prefix(&home.to_string_lossy().to_string()) {
            Some(rest) => format!("~{rest}"),
            None => parent,
        },
        None => parent,
    }
}

pub fn true_spelling(path: &Path) -> std::path::PathBuf {
    path.to_path_buf()
}

pub fn canonical_key(path: &Path) -> PathBuf {
    path.canonicalize()
        .unwrap_or_else(|_| lexically_normal(path))
}

/// Fold `.` and `..` away without touching the filesystem.
fn lexically_normal(path: &Path) -> PathBuf {
    use std::path::Component;

    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// What a record about a document is filed under: the file its path leads
/// to, spelled as the filesystem spells it, so a document reached through a
/// link or by another spelling has one record.
///
/// Unlike [`canonical_key`] the case is kept, because the key is written into
/// the record and read back as a path.
pub fn storage_key(document: &Path) -> String {
    let real = document
        .canonicalize()
        .unwrap_or_else(|_| document.to_path_buf());
    true_spelling(&real).to_string_lossy().into_owned()
}

/// A document as the lists name it: the folder it sits in, then its own name.
///
/// `samples/README.md`. A bare file name cannot tell three README.md apart and
/// a whole path does not fit a column, so every list that offers documents
/// says exactly this much and keeps the path for the row's title.
pub fn short_name(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    match folder_name(path) {
        folder if folder.is_empty() => name,
        folder => format!("{folder}/{name}"),
    }
}

/// The same name in its two halves: the folder with its slash, and the file.
///
/// The folder is there to tell two documents of one name apart, and that is
/// all it is there for, so a list draws it a step quieter than the name it
/// qualifies. Splitting is this function's job rather than each list's.
pub fn split_name(path: &Path) -> (String, String) {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());

    match folder_name(path) {
        folder if folder.is_empty() => (String::new(), name),
        folder => (format!("{folder}/"), name),
    }
}

/// The name of the folder a document sits in.
///
/// What a narrow column can afford: `daily.md` beside `notes` says which of
/// the three `daily.md`s this is, where the whole path would be the row and
/// leave no room for the name. The path itself is a tooltip away.
fn folder_name(path: &Path) -> String {
    path.parent()
        .and_then(|parent| parent.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn canonical_key_folds_parent_components() {
        let key = canonical_key(&p("/w/quietmark/docs/../crates"));
        assert_eq!(key, canonical_key(&p("/w/quietmark/crates")));
    }

    #[test]
    fn storage_key_of_a_missing_file_is_its_path() {
        assert_eq!(storage_key(&p("/nowhere/at/all.md")), "/nowhere/at/all.md");
    }

    #[test]
    fn a_path_outside_home_is_left_as_it_is() {
        assert_eq!(
            parent_label(&PathBuf::from("/etc/hosts")),
            "/etc".to_string()
        );
    }

    #[test]
    fn a_path_under_home_is_written_with_a_tilde() {
        let Some(home) = dirs::home_dir() else {
            return;
        };
        let path = home.join("notes").join("daily.md");
        // The separator is the platform's, since the label is a path with its
        // head replaced rather than a string built here.
        let expected = format!("~{}notes", std::path::MAIN_SEPARATOR);
        assert_eq!(parent_label(&path), expected);
    }

    #[test]
    fn a_document_is_named_by_its_folder_and_itself() {
        assert_eq!(
            short_name(&PathBuf::from("/a/b/samples/README.md")),
            "samples/README.md".to_string()
        );
    }

    #[test]
    fn a_document_with_no_folder_is_named_by_itself() {
        assert_eq!(
            short_name(&PathBuf::from("/README.md")),
            "README.md".to_string()
        );
    }

    #[test]
    fn the_two_halves_join_back_into_the_name() {
        let path = PathBuf::from("/a/samples/README.md");
        let (folder, name) = split_name(&path);
        assert_eq!(folder, "samples/".to_string());
        assert_eq!(name, "README.md".to_string());
        assert_eq!(format!("{folder}{name}"), short_name(&path));
    }

    #[test]
    fn a_folder_is_named_by_its_last_component() {
        assert_eq!(
            folder_name(&PathBuf::from("/a/b/notes/daily.md")),
            "notes".to_string()
        );
    }

    #[test]
    fn a_document_at_the_root_has_no_folder_name() {
        assert_eq!(folder_name(&PathBuf::from("/daily.md")), String::new());
    }

    #[test]
    fn a_document_with_no_folder_has_no_label() {
        assert_eq!(parent_label(&PathBuf::from("/")), String::new());
    }
}
