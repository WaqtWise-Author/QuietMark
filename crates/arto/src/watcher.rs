use notify_debouncer_full::notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_full::{new_debouncer, DebounceEventResult, Debouncer, RecommendedCache};
use parking_lot::Mutex;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::mpsc::{self, Receiver, Sender, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;

#[derive(Debug, Error)]
pub enum WatcherError {
    #[error("Failed to send watcher command")]
    CommandFailed,
    #[error("Failed to watch file system path: {0}")]
    Backend(#[from] notify_debouncer_full::notify::Error),
}

type WatcherResult<T> = Result<T, WatcherError>;

/// Global file watcher that manages file change notifications
pub struct FileWatcher {
    command_tx: UnboundedSender<FileWatcherCommand>,
    next: AtomicU64,
}

enum Subscription {
    File(Sender<()>),
    Directory(Sender<Vec<PathBuf>>),
}

enum FileWatcherCommand {
    Watch {
        path: PathBuf,
        id: u64,
        subscription: Subscription,
        result: oneshot::Sender<WatcherResult<()>>,
    },
    Unwatch {
        path: PathBuf,
        id: u64,
        directory: bool,
    },
}

type Senders<T> = HashMap<PathBuf, HashMap<u64, Sender<T>>>;

/// The receiver owns exactly one registration. Dropping it also unregisters after task cancellation.
pub struct Watch<T> {
    events: Receiver<T>,
    command_tx: UnboundedSender<FileWatcherCommand>,
    path: PathBuf,
    id: u64,
    directory: bool,
}

impl<T> Watch<T> {
    pub async fn recv(&mut self) -> Option<T> {
        self.events.recv().await
    }
}

impl Watch<Vec<PathBuf>> {
    pub fn blocking_recv(&mut self) -> Option<Vec<PathBuf>> {
        self.events.blocking_recv()
    }
}

impl<T> Drop for Watch<T> {
    fn drop(&mut self) {
        let _ = self.command_tx.send(FileWatcherCommand::Unwatch {
            path: std::mem::take(&mut self.path),
            id: self.id,
            directory: self.directory,
        });
    }
}

/// Who is told about a change: a file's watchers about the file itself, a
/// directory's about its direct children and the directory itself.
#[derive(Default)]
struct Watchers {
    files: Senders<()>,
    directories: Senders<Vec<PathBuf>>,
}

impl Watchers {
    fn notify(watchers: &Mutex<Self>, changed: &HashSet<PathBuf>) {
        let deliveries = {
            let watchers = watchers.lock();
            for path in watchers.changed_files(changed) {
                tracing::debug!(?path, "File changed");
                for sender in watchers.files[path].values() {
                    // One queued event is enough to reload the latest disk content.
                    let _ = sender.try_send(());
                }
            }
            watchers
                .changed_directories(changed)
                .into_iter()
                .map(|(directory, paths)| {
                    tracing::trace!(?directory, ?paths, "Direct directory content changed");
                    let senders = watchers.directories[directory]
                        .values()
                        .cloned()
                        .collect::<Vec<_>>();
                    (senders, paths)
                })
                .collect::<Vec<_>>()
        };
        // Slow subscribers must not hold up registration or cancellation.
        for (senders, paths) in deliveries {
            for sender in senders {
                let _ = sender.blocking_send(paths.clone());
            }
        }
    }

    fn watches_root(&self, root: &Path) -> bool {
        self.directories.contains_key(root) || self.files.keys().any(|file| file_root(file) == root)
    }

    fn changed_files<'a>(&'a self, changed: &'a HashSet<PathBuf>) -> Vec<&'a PathBuf> {
        changed
            .iter()
            .filter(|path| self.files.contains_key(*path))
            .collect()
    }

    /// Each watched directory something changed in, with what changed in it,
    /// in path order. Changes under `.git` are left out: a repository's
    /// bookkeeping churns on every command and is never something a reader
    /// is shown.
    fn changed_directories(&self, changed: &HashSet<PathBuf>) -> Vec<(&PathBuf, Vec<PathBuf>)> {
        let mut found: Vec<(&PathBuf, Vec<PathBuf>)> = self
            .directories
            .keys()
            .filter_map(|directory| {
                let paths: BTreeSet<&PathBuf> = changed
                    .iter()
                    .filter(|path| !path.components().any(|c| c.as_os_str() == ".git"))
                    .filter(|path| *path == directory || path.parent() == Some(directory))
                    .collect();
                (!paths.is_empty()).then(|| (directory, paths.into_iter().cloned().collect()))
            })
            .collect();
        found.sort_by_key(|(directory, _)| *directory);
        found
    }
}

fn add<T>(senders: &mut Senders<T>, path: PathBuf, id: u64, tx: Sender<T>) {
    senders.entry(path).or_default().insert(id, tx);
}

fn remove<T>(senders: &mut Senders<T>, path: &Path, id: u64) {
    if let Some(watchers) = senders.get_mut(path) {
        watchers.remove(&id);
        if watchers.is_empty() {
            senders.remove(path);
        }
    }
}

// Keep the watch on the parent so replacing the file through an atomic rename still emits events.
fn file_root(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}

type WatcherDebouncer = Debouncer<RecommendedWatcher, RecommendedCache>;

fn route_events(watchers: &Mutex<Watchers>, result: DebounceEventResult) {
    match result {
        Ok(events) => {
            let changed: HashSet<PathBuf> = events
                .into_iter()
                .flat_map(|event| event.event.paths)
                .collect();
            Watchers::notify(watchers, &changed);
        }
        Err(errors) => {
            for error in errors {
                tracing::error!(?error, "File watcher error");
            }
        }
    }
}

fn run_commands(
    debouncer: &mut WatcherDebouncer,
    watchers: &Mutex<Watchers>,
    mut commands: UnboundedReceiver<FileWatcherCommand>,
) {
    while let Some(command) = commands.blocking_recv() {
        match command {
            FileWatcherCommand::Watch {
                path,
                id,
                subscription,
                result,
            } => {
                let root: &Path = match &subscription {
                    Subscription::File(_) => file_root(&path),
                    Subscription::Directory(_) => &path,
                };
                let already_watched = watchers.lock().watches_root(root);
                if !already_watched {
                    if let Err(error) = debouncer.watch(root, RecursiveMode::NonRecursive) {
                        let _ = result.send(Err(error.into()));
                        continue;
                    }
                }
                let mut watchers = watchers.lock();
                match subscription {
                    Subscription::File(tx) => add(&mut watchers.files, path, id, tx),
                    Subscription::Directory(tx) => add(&mut watchers.directories, path, id, tx),
                }
                let _ = result.send(Ok(()));
            }
            FileWatcherCommand::Unwatch {
                path,
                id,
                directory,
            } => {
                let root: &Path = if directory { &path } else { file_root(&path) };
                let mut watchers = watchers.lock();
                let was_watched = watchers.watches_root(root);
                if directory {
                    remove(&mut watchers.directories, &path, id);
                } else {
                    remove(&mut watchers.files, &path, id);
                }
                if was_watched && !watchers.watches_root(root) {
                    drop(watchers);
                    if let Err(error) = debouncer.unwatch(root) {
                        tracing::warn!(?root, ?error, "Failed to unwatch");
                    }
                }
            }
        }
    }
    tracing::info!("File watcher command channel closed");
}

impl FileWatcher {
    fn new() -> Self {
        let (command_tx, command_rx) = mpsc::unbounded_channel::<FileWatcherCommand>();

        std::thread::spawn(move || {
            let watchers = Arc::new(Mutex::new(Watchers::default()));
            let debouncer = new_debouncer(Duration::from_millis(500), None, {
                let watchers = Arc::clone(&watchers);
                move |result| route_events(&watchers, result)
            });
            let mut debouncer = match debouncer {
                Ok(debouncer) => debouncer,
                Err(error) => {
                    tracing::error!(?error, "Failed to create file watcher");
                    return;
                }
            };
            tracing::info!("Global file watcher started");
            run_commands(&mut debouncer, &watchers, command_rx);
        });

        Self {
            command_tx,
            next: AtomicU64::new(0),
        }
    }

    fn subscribe<T>(
        &self,
        path: PathBuf,
        size: usize,
        subscription: impl FnOnce(Sender<T>) -> Subscription,
    ) -> WatcherResult<(Watch<T>, oneshot::Receiver<WatcherResult<()>>)> {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, events) = mpsc::channel(size);
        let (reply, result) = oneshot::channel();
        let subscription = subscription(tx);
        let directory = matches!(&subscription, Subscription::Directory(_));
        self.command_tx
            .send(FileWatcherCommand::Watch {
                path: path.clone(),
                id,
                subscription,
                result: reply,
            })
            .map_err(|_| WatcherError::CommandFailed)?;
        Ok((
            Watch {
                events,
                command_tx: self.command_tx.clone(),
                path,
                id,
                directory,
            },
            result,
        ))
    }

    pub async fn watch(&self, path: impl Into<PathBuf>) -> WatcherResult<Watch<()>> {
        let (watch, result) = self.subscribe(path.into(), 1, Subscription::File)?;
        result.await.map_err(|_| WatcherError::CommandFailed)??;
        Ok(watch)
    }

    pub async fn watch_directory_non_recursive(
        &self,
        path: impl Into<PathBuf>,
    ) -> WatcherResult<Watch<Vec<PathBuf>>> {
        let (watch, result) = self.subscribe(path.into(), 100, Subscription::Directory)?;
        result.await.map_err(|_| WatcherError::CommandFailed)??;
        Ok(watch)
    }

    /// Register a directory from a thread outside any async runtime.
    pub fn watch_directory_non_recursive_blocking(
        &self,
        path: impl Into<PathBuf>,
    ) -> WatcherResult<Watch<Vec<PathBuf>>> {
        let (watch, result) = self.subscribe(path.into(), 100, Subscription::Directory)?;
        result
            .blocking_recv()
            .map_err(|_| WatcherError::CommandFailed)??;
        Ok(watch)
    }
}

pub static FILE_WATCHER: LazyLock<FileWatcher> = LazyLock::new(FileWatcher::new);

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(paths: &[&str]) -> HashSet<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }

    fn watching(files: &[&str], directories: &[&str]) -> Watchers {
        let mut watchers = Watchers::default();
        for file in files {
            add(
                &mut watchers.files,
                PathBuf::from(*file),
                0,
                mpsc::channel(1).0,
            );
        }
        for directory in directories {
            add(
                &mut watchers.directories,
                PathBuf::from(*directory),
                0,
                mpsc::channel(1).0,
            );
        }
        watchers
    }

    #[test]
    fn a_file_is_told_about_itself_alone() {
        let watchers = watching(&["/w/a.md"], &[]);

        let changed = paths(&["/w/a.md", "/w/b.md"]);

        assert_eq!(
            watchers.changed_files(&changed),
            vec![&PathBuf::from("/w/a.md")]
        );
    }

    #[test]
    fn a_directory_is_told_which_of_its_children_changed() {
        let watchers = watching(&[], &["/w"]);

        let changed = paths(&["/w/b.md", "/w/a.md", "/w/sub/deep.md", "/elsewhere/c.md"]);

        assert_eq!(
            watchers.changed_directories(&changed),
            vec![(
                &PathBuf::from("/w"),
                vec![PathBuf::from("/w/a.md"), PathBuf::from("/w/b.md")]
            )]
        );
    }

    #[test]
    fn a_directory_is_told_about_itself() {
        let watchers = watching(&[], &["/w"]);

        let changed = paths(&["/w"]);

        assert_eq!(
            watchers.changed_directories(&changed),
            vec![(&PathBuf::from("/w"), vec![PathBuf::from("/w")])]
        );
    }

    #[test]
    fn a_repository_s_bookkeeping_is_not_a_change() {
        let watchers = watching(&[], &["/w", "/w/.git"]);

        let changed = paths(&["/w/.git", "/w/.git/index"]);

        assert!(watchers.changed_directories(&changed).is_empty());
    }

    #[test]
    fn dropping_the_older_subscription_keeps_the_newer_one_and_the_parent_watch() {
        let mut watchers = Watchers::default();
        let path = PathBuf::from("/w/a.md");
        let root = PathBuf::from("/w");
        let (older, mut old_rx) = mpsc::channel(1);
        let (newer, mut new_rx) = mpsc::channel(1);
        add(&mut watchers.files, path.clone(), 1, older);
        add(&mut watchers.files, path.clone(), 2, newer);
        add(
            &mut watchers.directories,
            root.clone(),
            3,
            mpsc::channel(1).0,
        );

        remove(&mut watchers.files, &path, 1);
        let watcher_state = Mutex::new(watchers);
        Watchers::notify(&watcher_state, &paths(&["/w/a.md"]));
        assert!(old_rx.try_recv().is_err());
        assert_eq!(new_rx.try_recv(), Ok(()));
        let mut watchers = watcher_state.into_inner();
        remove(&mut watchers.files, &path, 2);
        assert!(watchers.watches_root(&root));
        remove(&mut watchers.directories, &root, 3);
        assert!(!watchers.watches_root(&root));
    }

    #[test]
    fn what_changed_reaches_the_directory_s_watchers() {
        let mut watchers = Watchers::default();
        let (tx, mut rx) = mpsc::channel(1);
        add(&mut watchers.directories, PathBuf::from("/w"), 0, tx);

        Watchers::notify(&Mutex::new(watchers), &paths(&["/w/a.md"]));

        assert_eq!(rx.try_recv().unwrap(), vec![PathBuf::from("/w/a.md")]);
    }
}
