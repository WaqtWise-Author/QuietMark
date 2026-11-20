//! Where the socket lives and how the listener is created.

use crate::client::connect_with_timeout;
use interprocess::local_socket::{GenericFilePath, Listener, ListenerOptions, Stream, ToFsName};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// File name of the socket (Unix) or suffix of the pipe name (Windows).
pub const SOCKET_NAME: &str = "com.theauthor.quietmark.sock";

/// Timeout for IPC operations (connection, read, write).
pub const IPC_TIMEOUT: Duration = Duration::from_secs(5);

/// Maximum retries for listener creation (handles TOCTOU race conditions)
const MAX_LISTENER_RETRIES: u32 = 3;

/// Why the primary instance could not start listening.
#[derive(Debug, thiserror::Error)]
pub enum IpcError {
    #[error("{path} is not a valid socket name: {source}")]
    InvalidSocketName {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot create the socket directory {path}: {source}")]
    CreateSocketDirectory {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot listen on {path}: {source}")]
    Bind {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// Another process won the race to become primary between this
    /// process's connection attempt and its bind. Happens only when two
    /// launches start within milliseconds of each other.
    #[error("another instance became primary at {path} during initialization")]
    AnotherInstanceActive { path: PathBuf },
}

pub fn socket_path() -> PathBuf {
    // Windows named pipes are already isolated by session
    // Include username for additional safety
    let username = std::env::var("USERNAME").unwrap_or_else(|_| "user".to_string());
    PathBuf::from(format!(r"\\.\pipe\quietmark-{}-{}", username, SOCKET_NAME))
}

/// Check if an IO error indicates "address already in use".
pub(crate) fn is_address_in_use(err: &std::io::Error) -> bool {
    {
        // Windows error code for "pipe busy"
        // ERROR_PIPE_BUSY = 231
        // Note: ERROR_ACCESS_DENIED (5) is NOT included as it may indicate
        // legitimate permission issues unrelated to the pipe being in use
        err.raw_os_error() == Some(231)
    }
}

/// Set socket timeout for named pipes (Windows).
///
/// A no-op: a named pipe takes its timeout at creation, not on the stream,
/// and the `interprocess` crate owns that. Bounding a read here would need
/// `SetNamedPipeHandleState` or overlapped I/O.
///
/// # This leaves a read unbounded
///
/// It did not matter while a handoff only wrote. It does now: every handoff
/// reads the answer to `initialize`, so an instance that accepts the
/// connection and then never replies — a wedged handler thread — hangs the
/// launch instead of failing within [`IPC_TIMEOUT`]. `connect_with_timeout`
/// bounds only the connect.
///
/// Left as it is rather than half-solved here, because Windows support is
/// not yet claimed at all and the fix belongs with the rest of it.
pub(crate) fn set_socket_timeout(_stream: &Stream, _timeout: Duration) -> std::io::Result<()> {
    Ok(())
}

/// A no-op on named pipes, whose reads are unbounded already (Windows).
pub(crate) fn clear_read_timeout(_stream: &Stream) -> std::io::Result<()> {
    Ok(())
}

pub fn cleanup_socket() -> std::io::Result<()> {
    // Windows named pipes are automatically cleaned up by the OS
    Ok(())
}

/// Try to create a listener, handling stale socket files safely.
///
/// This avoids race conditions by:
/// 1. First trying to create the listener directly
/// 2. If that fails with "address in use", checking if the socket is actually active
/// 3. Only removing the socket if it's confirmed to be stale (can't connect)
/// 4. Retrying with exponential backoff if another process races us
pub(crate) fn try_create_listener(socket_path: &Path) -> Result<Listener, IpcError> {
    for attempt in 0..MAX_LISTENER_RETRIES {
        match try_create_listener_once(socket_path) {
            Ok(listener) => return Ok(listener),
            Err(e) => {
                if attempt + 1 < MAX_LISTENER_RETRIES {
                    // Exponential backoff: 10ms, 20ms, 40ms...
                    let delay = Duration::from_millis(10 * (1 << attempt));
                    tracing::debug!(
                        attempt = attempt + 1,
                        ?delay,
                        error = %e,
                        "Listener creation failed, retrying"
                    );
                    std::thread::sleep(delay);
                } else {
                    return Err(e);
                }
            }
        }
    }
    unreachable!()
}

/// Single attempt to create a listener.
fn try_create_listener_once(socket_path: &Path) -> Result<Listener, IpcError> {
    let to_name = || {
        socket_path
            .to_fs_name::<GenericFilePath>()
            .map_err(|source| IpcError::InvalidSocketName {
                path: socket_path.to_path_buf(),
                source,
            })
    };
    let bind_error = |source| IpcError::Bind {
        path: socket_path.to_path_buf(),
        source,
    };

    // First attempt - try to create listener directly
    match ListenerOptions::new().name(to_name()?).create_sync() {
        Ok(listener) => return Ok(listener),
        Err(e) => {
            if !is_address_in_use(&e) {
                return Err(bind_error(e));
            }
            tracing::debug!("Socket exists, checking if it's stale");
        }
    }

    // Socket exists - check if it's active by trying to connect (with short timeout)
    let check_timeout = Duration::from_secs(1);
    if connect_with_timeout(socket_path, check_timeout).is_some() {
        // Another instance became primary between our initial check and listener creation.
        // This is a valid race during concurrent launches; the caller may choose to retry.
        return Err(IpcError::AnotherInstanceActive {
            path: socket_path.to_path_buf(),
        });
    }

    // Second attempt after removing stale socket
    ListenerOptions::new()
        .name(to_name()?)
        .create_sync()
        .map_err(bind_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_address_in_use_ignores_unrelated_errors() {
        let err = std::io::Error::new(std::io::ErrorKind::NotFound, "not found");
        assert!(!is_address_in_use(&err));
    }
}
