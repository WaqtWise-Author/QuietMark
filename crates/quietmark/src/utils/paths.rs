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
    match dirs::home_dir().map(|home| parent.strip_prefix(home).map(Path::to_path_buf)) {
        Some(Ok(rest)) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(Ok(rest)) => format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display()),
        _ => parent.display().to_string(),
    }
}

/// `path` as the reader would write it.
///
/// Asked for the real path of a file, Windows answers in a long spelling,
/// `\\?\C:\notes`, where a dialog, a listing and the reader all say
/// `C:\notes`. The two are one folder and not equal, so whatever is kept or
/// compared goes through here first. Nothing on disk is looked at.
pub fn true_spelling(path: &Path) -> PathBuf {
    dunce::simplified(path).to_path_buf()
}

/// The one spelling of the file or folder `path` leads to.
pub fn canonical_key(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap_or_else(|_| lexically_normal(&true_spelling(path)))
}

/// Whether a row listing `row` stands for the document `open`, which is
/// spelled by [`canonical_key`].
///
/// A row is spelled by the folder it was found through, which can be a mapped
/// drive or a link. The disk is asked only about a row of the same name.
pub fn is_same_file(row: &Path, open: &Path) -> bool {
    row == open || (row.file_name() == open.file_name() && canonical_key(row) == open)
}

/// `path` as the tree under `root` spells it, if it is there.
pub fn spelled_under(root: &Path, path: &Path) -> PathBuf {
    if path.starts_with(root) {
        return path.to_path_buf();
    }
    match canonical_key(path).strip_prefix(canonical_key(root)) {
        Ok(rest) if rest.as_os_str().is_empty() => root.to_path_buf(),
        Ok(rest) => root.join(rest),
        Err(_) => path.to_path_buf(),
    }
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
/// the record and read back as a path. The long spelling is kept too: the
/// records already on a reader's disk are named after it.
pub fn storage_key(document: &Path) -> String {
    let real = document
        .canonicalize()
        .unwrap_or_else(|_| long_spelling(document));
    real.to_string_lossy().into_owned()
}

/// The spelling Windows gives a real path, for one that is not there to ask
/// about: a document gone for a moment keeps its record.
fn long_spelling(path: &Path) -> PathBuf {
    #[cfg(windows)]
    if let Some(std::path::Component::Prefix(prefix)) = path.components().next() {
        if matches!(prefix.kind(), std::path::Prefix::Disk(_)) && path.is_absolute() {
            let mut long = std::ffi::OsString::from(r"\\?\");
            long.push(lexically_normal(path));
            return long.into();
        }
    }
    path.to_path_buf()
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
    fn a_folder_that_only_begins_like_home_is_not_under_it() {
        let Some(home) = dirs::home_dir() else {
            return;
        };
        let mut beside = home.clone().into_os_string();
        beside.push("-other");
        let beside = PathBuf::from(beside);
        assert_eq!(
            parent_label(&beside.join("a.md")),
            beside.display().to_string()
        );
        assert_eq!(parent_label(&home.join("a.md")), "~");
    }

    /// A folder picked in a dialog and a document opened from Windows are
    /// spelled differently, and meet in the tree.
    #[cfg(windows)]
    #[test]
    fn a_document_and_its_row_are_spelled_alike() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dunce::canonicalize(dir.path()).unwrap();
        let file = folder.join("a.md");
        std::fs::write(&file, "").unwrap();
        let long = file.canonicalize().unwrap();

        assert!(long.to_string_lossy().starts_with(r"\\?\"), "{long:?}");
        assert_eq!(canonical_key(&long), file);
        assert_eq!(true_spelling(&long), file);
        assert!(is_same_file(&file, &canonical_key(&long)));
        // What the highlights are filed under has not moved, whether or not
        // the document is there.
        assert_eq!(storage_key(&file), long.to_string_lossy());
        std::fs::remove_file(&file).unwrap();
        assert_eq!(storage_key(&file), long.to_string_lossy());
        assert_eq!(canonical_key(&long), file);
    }

    #[cfg(unix)]
    #[test]
    fn a_row_found_through_a_link_is_the_document_it_leads_to() {
        let dir = tempfile::tempdir().unwrap();
        let real = canonical_key(dir.path()).join("real");
        std::fs::create_dir_all(real.join("sub")).unwrap();
        std::fs::write(real.join("sub/a.md"), "").unwrap();
        std::fs::write(real.join("a.md"), "").unwrap();
        let link = dir.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let open = real.join("sub/a.md");

        assert!(is_same_file(&link.join("sub/a.md"), &open));
        assert!(!is_same_file(&link.join("a.md"), &open));
        assert_eq!(spelled_under(&link, &open), link.join("sub/a.md"));
        assert_eq!(spelled_under(&link, &real), link);
        assert_eq!(spelled_under(&real.join("sub"), &real), real);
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
