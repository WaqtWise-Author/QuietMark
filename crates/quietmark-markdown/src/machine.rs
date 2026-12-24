//! Whether a path a document wrote leads to another computer.
//!
//! Windows opens `\\host\share\file` by signing in to `host` with the
//! reader's own account, and it does so for a program that only asks whether
//! the file is there. A document could therefore have the reader's machine
//! introduce itself to any address it names, by being opened. So no such path
//! is touched until the reader clicks it.

use std::path::Path;

/// Whether a reference written in a document in `base_dir` names a file on a
/// computer other than the one that document is on.
///
/// A document kept on a server may point at that server: it is where the
/// reader already is. `path` is judged as written and percent-decoded, since
/// opening it tries both.
pub fn on_another_machine(base_dir: &Path, path: &str) -> bool {
    let decoded = percent_encoding::percent_decode_str(path).decode_utf8_lossy();
    let leaves = |path: &str| elsewhere(base_dir, Path::new(path));
    leaves(path) || leaves(&decoded)
}

/// The same for a path that is a path already.
pub(crate) fn elsewhere(base_dir: &Path, path: &Path) -> bool {
    host(path).is_some_and(|there| host(base_dir) != Some(there))
}

/// The computer a Windows path names, or `None` for a path on this one.
///
/// A path to a device (`\\.\…`) or into the system's own namespace names a
/// place no document has any business in, and counts as a computer of that
/// name. `\\?\C:\…` is an ordinary path in its long spelling.
fn host(path: &Path) -> Option<String> {
    let path = path.to_string_lossy().replace('\\', "/");
    if let Some(rest) = path
        .strip_prefix("//?/")
        .or_else(|| path.strip_prefix("/??/"))
    {
        let mut parts = rest.split('/');
        let first = parts.next().unwrap_or_default();
        return match first.as_bytes() {
            [drive, b':'] if drive.is_ascii_alphabetic() => None,
            _ if first.eq_ignore_ascii_case("UNC") => {
                Some(parts.next().unwrap_or_default().to_lowercase())
            }
            _ => Some("?".to_string()),
        };
    }
    let rest = path.strip_prefix("//")?;
    Some(rest.split('/').next().unwrap_or_default().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn from(base: &str, path: &str) -> bool {
        on_another_machine(Path::new(base), path)
    }

    #[test]
    fn a_path_to_a_server_is_on_another_machine_however_it_is_spelled() {
        for path in [
            r"\\host\share\a.png",
            "//host/share/a.png",
            r"/\host/share/a.png",
            r"\\?\UNC\host\share\a.png",
            r"\??\UNC\host\share\a.png",
            "%5C%5Chost%5Cshare%5Ca.md",
            "%2F/host/share/a.md",
            r"\\.\pipe\x",
            r"\\?\GLOBALROOT\Device\x",
        ] {
            assert!(from(r"\\?\C:\notes", path), "{path}");
        }
    }

    #[test]
    fn a_path_on_this_machine_is_not() {
        for path in [
            "a.png",
            "../a.png",
            "/a.png",
            r"C:\a.png",
            r"\\?\C:\notes\a.md",
            "my%20notes.md",
        ] {
            assert!(!from(r"C:\notes", path), "{path}");
        }
    }

    #[test]
    fn a_document_on_a_server_may_point_at_that_server_alone() {
        let base = r"\\?\UNC\Server\share\notes";
        assert!(!from(base, r"\\server\other\a.png"));
        assert!(!from(base, "a.png"));
        assert!(from(base, r"\\stranger\share\a.png"));
    }
}
