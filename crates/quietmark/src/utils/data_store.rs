//! Persistent reader data: records written atomically, or one value in one
//! JSON file ([`JsonFile`]), shared by every window ([`Shared`]).
//! Reader data, such as bookmarks and highlights, is independent of caches.

use parking_lot::{RwLock, RwLockReadGuard};
use quietmark_config::Access;
use serde::de::DeserializeOwned;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::broadcast;

/// Write `bytes` to `path` whole or not at all: a reader never sees half a
/// record, even when the app stops half-way through writing one.
///
/// What is kept here is the reader's own — saved annotations and reading
/// state — so a directory or a record this creates is readable
/// by its owner alone, whatever the documents themselves allow.
pub(crate) fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    quietmark_config::write_atomically(path, bytes, Access::Private)
}

/// How often a file another program holds is tried, and the wait between.
const READ_ATTEMPTS: u32 = 5;
const READ_PAUSE: Duration = Duration::from_millis(60);

/// Read `path`, trying again for a moment when it is there and cannot be
/// read: a virus scanner or a backup has a file to itself only briefly.
pub(crate) fn read_patiently(path: &Path) -> io::Result<Vec<u8>> {
    let mut attempt = 1;
    loop {
        match fs::read(path) {
            Err(err) if err.kind() != io::ErrorKind::NotFound && attempt < READ_ATTEMPTS => {
                attempt += 1;
                std::thread::sleep(READ_PAUSE);
            }
            result => return result,
        }
    }
}

/// Move a record nobody can make sense of out of the way, so that what is
/// saved next does not replace it: `list.json` becomes `list.json.damaged`,
/// or the first such name that is free.
pub(crate) fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let kept = (1..)
        .map(|count| match count {
            1 => path.with_file_name(format!("{name}.damaged")),
            _ => path.with_file_name(format!("{name}.damaged-{count}")),
        })
        .find(|kept| !kept.exists())
        .expect("the names never run out");
    fs::rename(path, &kept)?;
    tracing::warn!(path = %path.display(), kept = %kept.display(), "Set a damaged file aside");
    Ok(kept)
}

/// The name a record is filed under: the SHA-256 of `parts`, separated by
/// a NUL so that no two lists of parts run together into the same bytes,
/// in hex, with `extension`.
pub(crate) fn record_file_name(parts: &[&str], extension: &str) -> String {
    let mut hash = Sha256::new();
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            hash.update([0]);
        }
        hash.update(part.as_bytes());
    }
    let digest: [u8; 32] = hash.finalize().into();
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("{hex}.{extension}")
}

/// `<platform data dir>/quietmark/<name>`, or `~/.quietmark/<name>` when the platform
/// has no data directory, or just `<name>` as a last resort.
///
/// This is for what the app writes about itself — bookmarks, the visit
/// history, the last window's state — as opposed to `config.json`, which a
/// reader edits by hand and which lives in the configuration directory
/// instead.
pub(crate) fn app_data_file(name: &str) -> PathBuf {
    if let Some(mut path) = dirs::data_local_dir() {
        path.push("quietmark");
        path.push(name);
        return path;
    }

    if let Some(mut path) = dirs::home_dir() {
        path.push(".quietmark");
        path.push(name);
        return path;
    }

    PathBuf::from(name)
}

/// One value kept as one JSON file.
///
/// What is kept this way is a convenience — a list the reader built up, the
/// size of the last window — so a file that is missing or cannot be read
/// starts the value over rather than stopping anything. The file itself is
/// never what is given up: one that does not parse is set aside, and one that
/// could not be read is not written over.
pub(crate) struct JsonFile<T> {
    path: PathBuf,
    discard_when: Option<fn(&T) -> bool>,
    tidy: Option<fn(T) -> T>,
    /// There is something in the file, and it has not been read.
    unread: AtomicBool,
}

impl<T: Serialize + DeserializeOwned + Default> JsonFile<T> {
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            discard_when: None,
            tidy: None,
            unread: AtomicBool::new(false),
        }
    }

    /// Remove the file instead of writing a value `empty` calls empty.
    pub fn discarded_when(self, empty: fn(&T) -> bool) -> Self {
        Self {
            discard_when: Some(empty),
            ..self
        }
    }

    /// Put a value through `tidy` whenever it is read from the file.
    pub fn tidied_by(self, tidy: fn(T) -> T) -> Self {
        Self {
            tidy: Some(tidy),
            ..self
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The value the file holds, or the default when there is none to read.
    pub fn load_or_default(&self) -> T {
        self.unread.store(false, Ordering::Relaxed);
        let content = match read_patiently(&self.path) {
            Ok(content) => content,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return T::default(),
            Err(err) => {
                tracing::warn!(path = %self.path.display(), %err, "Leaving an unreadable file alone");
                self.unread.store(true, Ordering::Relaxed);
                return T::default();
            }
        };
        let value = serde_json::from_slice(&content).unwrap_or_else(|err| {
            tracing::warn!(path = %self.path.display(), %err, "A file does not parse");
            if set_aside(&self.path).is_err() {
                self.unread.store(true, Ordering::Relaxed);
            }
            T::default()
        });
        match self.tidy {
            Some(tidy) => tidy(value),
            None => value,
        }
    }

    /// The value the file holds, if it could not be read before and can be
    /// now.
    fn load_belated(&self) -> Option<T> {
        if !self.unread.load(Ordering::Relaxed) {
            return None;
        }
        let value = self.load_or_default();
        (!self.unread.load(Ordering::Relaxed)).then_some(value)
    }

    pub fn save(&self, value: &T) -> io::Result<()> {
        if self.unread.load(Ordering::Relaxed) {
            match set_aside(&self.path) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => return Err(err),
                _ => self.unread.store(false, Ordering::Relaxed),
            }
        }
        if self.discard_when.is_some_and(|empty| empty(value)) {
            return match fs::remove_file(&self.path) {
                Err(err) if err.kind() != io::ErrorKind::NotFound => Err(err),
                _ => Ok(()),
            };
        }
        write_atomically(&self.path, &serde_json::to_vec_pretty(value)?)
    }
}

/// A value every window shares, kept on disk, with word sent out whenever it
/// changes so that open windows draw it again.
pub(crate) struct Shared<T> {
    value: RwLock<T>,
    file: JsonFile<T>,
    changed: broadcast::Sender<()>,
}

impl<T: Serialize + DeserializeOwned + Default> Shared<T> {
    /// What `file` holds, or the default.
    pub fn load(file: JsonFile<T>) -> Self {
        let value = file.load_or_default();
        Self::new(file, value)
    }

    /// `value`, kept in `file` from the next change on.
    pub fn new(file: JsonFile<T>, value: T) -> Self {
        Self {
            value: RwLock::new(value),
            file,
            changed: broadcast::channel(16).0,
        }
    }

    pub fn read(&self) -> RwLockReadGuard<'_, T> {
        self.value.read()
    }

    /// Told after every change [`Shared::update`] keeps.
    pub fn subscribe(&self) -> broadcast::Receiver<()> {
        self.changed.subscribe()
    }

    /// Change the value with `change`, which says whether it changed
    /// anything. Only a change is written out and announced: a request that
    /// leaves the value as it was neither rewrites the file nor makes every
    /// window draw again.
    pub fn update<R>(&self, change: impl FnOnce(&mut T) -> (R, bool)) -> R {
        let (result, changed) = {
            let mut value = self.value.write();
            if let Some(kept) = self.file.load_belated() {
                *value = kept;
            }
            let (result, changed) = change(&mut value);
            if changed {
                self.save_locked(&value);
            }
            (result, changed)
        };
        if changed {
            let _ = self.changed.send(());
        }
        result
    }

    /// Write the value out as it stands, without announcing anything: for a
    /// change [`Shared::update`] was told to keep in memory alone.
    pub fn save(&self) {
        self.save_locked(&self.value.read());
    }

    fn save_locked(&self, value: &T) {
        if let Err(err) = self.file.save(value) {
            tracing::warn!(path = %self.file.path().display(), %err, "Failed to save");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // === JsonFile ===

    #[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
    struct List {
        items: Vec<String>,
    }

    fn list(items: &[&str]) -> List {
        List {
            items: items.iter().map(|item| item.to_string()).collect(),
        }
    }

    #[test]
    fn app_data_lives_in_the_platform_data_directory() {
        let Some(dir) = dirs::data_local_dir() else {
            return;
        };
        assert_eq!(
            app_data_file("bookmarks.json"),
            dir.join("quietmark").join("bookmarks.json")
        );
    }

    #[test]
    fn a_missing_file_reads_as_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let file = JsonFile::<List>::at(dir.path().join("list.json"));

        assert_eq!(file.load_or_default(), List::default());
    }

    #[test]
    fn a_file_that_does_not_parse_reads_as_the_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        fs::write(&path, "{ not json").unwrap();

        assert_eq!(
            JsonFile::<List>::at(&path).load_or_default(),
            List::default()
        );
    }

    #[test]
    fn a_damaged_file_is_kept_beside_what_replaces_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        let file = JsonFile::<List>::at(&path);
        for damaged in ["{ first", "{ second"] {
            fs::write(&path, damaged).unwrap();
            file.load_or_default();
            file.save(&list(&["new"])).unwrap();
        }

        let kept = |name: &str| fs::read_to_string(dir.path().join(name)).unwrap();
        assert_eq!(kept("list.json.damaged"), "{ first");
        assert_eq!(kept("list.json.damaged-2"), "{ second");
        assert_eq!(file.load_or_default(), list(&["new"]));
    }

    /// A folder in the file's place is a file that is there and cannot be
    /// read, on every system.
    #[test]
    fn a_file_that_could_not_be_read_is_never_written_over() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        fs::create_dir(&path).unwrap();
        fs::write(path.join("inside"), "the reader's").unwrap();
        let file = JsonFile::<List>::at(&path);

        assert_eq!(file.load_or_default(), List::default());
        file.save(&list(&["new"])).unwrap();

        assert_eq!(
            fs::read_to_string(dir.path().join("list.json.damaged").join("inside")).unwrap(),
            "the reader's"
        );
        assert_eq!(file.load_or_default(), list(&["new"]));
    }

    #[test]
    fn a_file_that_can_be_read_after_all_is_taken_up_before_a_change() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        fs::create_dir(&path).unwrap();
        let shared = Shared::<List>::load(JsonFile::at(&path));
        fs::remove_dir(&path).unwrap();
        fs::write(&path, r#"{"items":["old"]}"#).unwrap();

        shared.update(|list| {
            list.items.push("new".to_string());
            ((), true)
        });

        assert_eq!(
            JsonFile::<List>::at(&path).load_or_default(),
            list(&["old", "new"])
        );
    }

    #[test]
    fn what_is_saved_is_loaded_again() {
        let dir = tempfile::tempdir().unwrap();
        let file = JsonFile::<List>::at(dir.path().join("nested").join("list.json"));

        file.save(&list(&["a", "b"])).unwrap();

        assert_eq!(file.load_or_default(), list(&["a", "b"]));
    }

    #[test]
    fn a_saved_file_is_pretty_printed_json() {
        let dir = tempfile::tempdir().unwrap();
        let file = JsonFile::<List>::at(dir.path().join("list.json"));

        file.save(&list(&["a"])).unwrap();

        assert_eq!(
            fs::read_to_string(file.path()).unwrap(),
            serde_json::to_string_pretty(&list(&["a"])).unwrap()
        );
    }

    #[test]
    fn a_value_called_empty_removes_the_file_instead() {
        let dir = tempfile::tempdir().unwrap();
        let file = JsonFile::<List>::at(dir.path().join("list.json"))
            .discarded_when(|list| list.items.is_empty());
        file.save(&list(&["a"])).unwrap();

        file.save(&List::default()).unwrap();
        assert!(!file.path().exists());

        // Nothing there to remove is not an error.
        file.save(&List::default()).unwrap();
    }

    /// Read late or on time, a list is put in order the same way.
    #[test]
    fn a_file_read_late_is_tidied_as_well() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("list.json");
        fs::create_dir(&path).unwrap();
        let shared = Shared::<List>::load(JsonFile::at(&path).tidied_by(|mut list: List| {
            list.items.dedup();
            list
        }));
        fs::remove_dir(&path).unwrap();
        fs::write(&path, r#"{"items": ["a", "a"]}"#).unwrap();

        shared.update(|list| {
            list.items.push("b".to_string());
            ((), true)
        });

        assert_eq!(*shared.read(), list(&["a", "b"]));
    }

    // === Shared ===

    fn shared(dir: &tempfile::TempDir) -> Shared<List> {
        Shared::load(JsonFile::at(dir.path().join("list.json")))
    }

    #[test]
    fn a_shared_value_starts_from_its_file() {
        let dir = tempfile::tempdir().unwrap();
        JsonFile::at(dir.path().join("list.json"))
            .save(&list(&["a"]))
            .unwrap();

        assert_eq!(*shared(&dir).read(), list(&["a"]));
    }

    #[test]
    fn a_change_is_saved_and_announced() {
        let dir = tempfile::tempdir().unwrap();
        let shared = shared(&dir);
        let mut changed = shared.subscribe();

        let answer = shared.update(|list| {
            list.items.push("a".to_string());
            (42, true)
        });

        assert_eq!(answer, 42);
        assert_eq!(
            JsonFile::<List>::at(dir.path().join("list.json")).load_or_default(),
            list(&["a"])
        );
        assert!(changed.try_recv().is_ok());
    }

    #[test]
    fn what_changed_nothing_is_neither_saved_nor_announced() {
        let dir = tempfile::tempdir().unwrap();
        let shared = shared(&dir);
        let mut changed = shared.subscribe();

        shared.update(|_| ((), false));

        assert!(!dir.path().join("list.json").exists());
        assert!(changed.try_recv().is_err());
    }

    #[test]
    fn a_change_kept_in_memory_goes_out_with_the_next_save() {
        let dir = tempfile::tempdir().unwrap();
        let shared = shared(&dir);
        let mut changed = shared.subscribe();

        shared.update(|list| {
            list.items.push("a".to_string());
            ((), false)
        });
        assert!(!dir.path().join("list.json").exists());
        shared.save();

        assert_eq!(
            JsonFile::<List>::at(dir.path().join("list.json")).load_or_default(),
            list(&["a"])
        );
        assert!(changed.try_recv().is_err());
    }

    #[test]
    fn a_file_name_is_the_hash_of_its_parts() {
        let mut hash = Sha256::new();
        hash.update(b"/notes/a.md");
        hash.update([0]);
        hash.update(b"translate");
        let digest: [u8; 32] = hash.finalize().into();
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();

        assert_eq!(
            record_file_name(&["/notes/a.md", "translate"], "json"),
            format!("{hex}.json")
        );
        assert_ne!(
            record_file_name(&["/notes/a.md", "translate"], "json"),
            record_file_name(&["/notes/a.mdtranslate"], "json")
        );
    }
}
