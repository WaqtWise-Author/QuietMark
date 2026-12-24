mod parked;
mod queue;
pub mod ready;
mod request;
mod state;
mod subscribers;
mod window_selection;

// Listed rather than glob-imported: this module wraps `cleanup_socket` and
// the server start-up with logging and shutdown handling, and the rest of
// the app should reach the transport only through those wrappers.
pub use parked::{abandon as abandon_parked, answer as answer_parked, refuse as refuse_parked};
pub use queue::*;
pub use quietmark_lsp::{OpenEvent, OpenRequest, SendResult};
pub use request::*;
pub use state::{report_window_closed, report_window_state};

use crate::cli::CliInvocation;
use dioxus::desktop::tao::window::WindowId;
use dioxus::prelude::ReadableExt;
use queue::drain_events;
use window_selection::{select_target_window, select_target_window_with_behavior};

/// Try to hand this launch's request to an already running instance.
///
/// A connection that failed before anything was written is folded into
/// `NoExistingInstance`, so a primary that died mid-handshake does not stop
/// the user from opening anything. Everything past that point is reported
/// as it happened: once the request has gone out, the caller must not start
/// a second app, and only [`SendResult`] can tell it so.
pub fn try_send_to_existing_instance(invocation: &CliInvocation) -> SendResult {
    let event = open_event_for_invocation(invocation);
    match quietmark_lsp::send_to_existing_instance(
        peer_info("quietmark-cli"),
        &event,
        invocation.wait_ready,
    ) {
        SendResult::Failed(error) => {
            tracing::warn!(%error, "Could not reach a running instance; becoming primary");
            SendResult::NoExistingInstance
        }
        result => result,
    }
}

fn peer_info(name: &str) -> quietmark_lsp::PeerInfo {
    quietmark_lsp::PeerInfo {
        name: name.to_string(),
        version: Some(env!("QUIETMARK_BUILD_VERSION").to_string()),
    }
}

/// What a launch turned out to be.
pub enum Claim<S = quietmark_lsp::Server> {
    /// The app itself: later launches connect to this.
    Primary(S),
    /// One of several: a running instance was given the request.
    HandedOver(SendResult),
}

/// How often a launch that found no instance, and then could not become it,
/// starts over, and how long it waits in between.
const CLAIM_ATTEMPTS: u32 = 40;
const CLAIM_PAUSE: std::time::Duration = std::time::Duration::from_millis(50);

/// Hand this launch's request to the running instance, or claim the name
/// that makes this process the one later launches will find.
///
/// Opening several documents at once starts several copies of the app, and
/// all of them may find nobody listening. One claims the name; the others
/// ask again, and by then there is somebody to ask, so that each document
/// is opened by whoever won.
pub fn hand_over_or_claim(invocation: &CliInvocation) -> Result<Claim, quietmark_lsp::IpcError> {
    settle(
        || try_send_to_existing_instance(invocation),
        quietmark_lsp::Server::bind,
        || std::thread::sleep(CLAIM_PAUSE),
    )
}

fn settle<S, E>(
    mut send: impl FnMut() -> SendResult,
    mut claim: impl FnMut() -> Result<S, E>,
    pause: impl Fn(),
) -> Result<Claim<S>, E> {
    let mut attempt = 1;
    loop {
        match send() {
            SendResult::NoExistingInstance | SendResult::Failed(_) => {}
            result => return Ok(Claim::HandedOver(result)),
        }
        match claim() {
            Ok(server) => return Ok(Claim::Primary(server)),
            Err(error) if attempt == CLAIM_ATTEMPTS => return Err(error),
            Err(_) => {}
        }
        attempt += 1;
        pause();
    }
}

pub fn start_ipc_server(server: quietmark_lsp::Server) {
    std::thread::spawn(move || {
        tracing::info!(socket_path = ?server.socket_path(), "IPC server ready for connections");

        server.serve(
            peer_info("quietmark"),
            |call, responder| {
                push_queued_event(QueuedEvent {
                    call,
                    responder: Some(responder),
                });
                wake_main_thread();
            },
            subscribers::subscribe,
        );
    });
}

/// Remove the IPC socket file on clean exit.
///
/// This prevents stale socket detection on next startup.
pub fn cleanup_socket() {
    match quietmark_lsp::cleanup_socket() {
        Ok(()) => tracing::debug!("IPC socket cleaned up"),
        Err(error) => tracing::warn!(%error, "Failed to remove IPC socket on cleanup"),
    }
}

/// Wake the main thread to process pending IPC events.
///
/// Tao offers no way to run code on the main thread from another one, and
/// the proxy that posts to its event loop is out of reach: Dioxus keeps the
/// loop's event type private. A Dioxus task's waker does post that event,
/// so every main window keeps a task waiting on [`main_thread_wanted`], and
/// releasing it makes the loop run an iteration whose `MainEventsCleared`
/// drains the queue.
fn wake_main_thread() {
    notify_waiting_window();
}

/// Released by the IPC thread when it has queued work for the main thread.
static MAIN_THREAD_WANTED: tokio::sync::Notify = tokio::sync::Notify::const_new();

/// `notify_one` rather than `notify_waiters`: it keeps the wake for a window
/// that is not waiting yet, and one window coming round is enough, since the
/// drain is not per window.
fn notify_waiting_window() {
    MAIN_THREAD_WANTED.notify_one();
}

/// Resolves once the IPC thread has queued work for the main thread.
///
/// Only a window's task should await it, for the event loop iteration that
/// waking the task causes; the work itself is done by the event handler.
pub async fn main_thread_wanted() {
    MAIN_THREAD_WANTED.notified().await;
}

pub fn process_pending_events() {
    let Some(desktop) = crate::window::get_any_main_window() else {
        // No window available yet; events stay in queue for later processing
        return;
    };

    let events = drain_events();
    for event in events {
        handle_event_on_main_thread(&desktop, event);
    }
}

/// Process all main-thread IPC tasks.
///
/// This drains the open-event queue and handles pending graceful shutdown.
pub fn process_main_thread_tasks() {
    process_pending_events();
}

/// Handle a single event by creating/showing windows. Runs on main thread.
fn handle_event_on_main_thread(
    desktop: &std::rc::Rc<dioxus::desktop::DesktopService>,
    queued: QueuedEvent,
) {
    let QueuedEvent { call, responder } = queued;

    let (event, wait_ready) = match call {
        quietmark_lsp::Call::Apply { event, wait_ready } => (event, wait_ready),
        quietmark_lsp::Call::State(params) => {
            if let Some(responder) = responder {
                responder.ok(state::describe(&params));
            }
            return;
        }
        quietmark_lsp::Call::Goto(params) => {
            if let Some(responder) = responder {
                match state::goto(&params) {
                    Ok(result) => responder.ok(result),
                    Err(error) => responder.err(error),
                }
            }
            return;
        }
        quietmark_lsp::Call::Selection(params) => {
            if let Some(responder) = responder {
                state::selection(&params, responder);
            }
            return;
        }
        quietmark_lsp::Call::Capture(params) => {
            if let Some(responder) = responder {
                state::capture(&params, responder);
            }
            return;
        }
    };

    // Only a request that asked to wait travels on: it is answered by
    // whichever window ends up drawing it. Everything else is answered here,
    // below, once it has actually been applied — not when it was queued,
    // which is all the protocol crate could have known.
    let (waiting, answer_when_applied) = if wait_ready {
        (responder, None)
    } else {
        (None, responder)
    };

    match event {
        OpenEvent::Open(request) => {
            tracing::debug!(?request, "Processing open request event");
            open_request_with_behavior(desktop, request, waiting);
        }
        OpenEvent::Reopen {
            behavior,
            behind,
            window,
        } => {
            tracing::debug!(?behavior, behind, ?window, "Processing reopen event");
            reopen_with_behavior(desktop, behavior, behind, window, waiting);
        }
    }

    if let Some(responder) = answer_when_applied {
        responder.ok(quietmark_lsp::AppliedResult { ready: false });
    }
}

fn open_request_with_behavior(
    desktop: &std::rc::Rc<dioxus::desktop::DesktopService>,
    request: OpenRequest,
    ready: Option<quietmark_lsp::Responder>,
) {
    let behavior = request
        .behavior
        .unwrap_or(crate::config::FileOpenBehavior::LastFocused);

    if let Some(window_id) = select_target_window_with_behavior(behavior) {
        // Tao's event callback has no active Dioxus runtime. Opening a tab
        // dismisses its global context menu and evaluates JavaScript, so the
        // operation must run with the target reader's runtime AND scope.
        if crate::window::main::with_window_state(window_id, |mut state| {
            apply_open_request_to_state(&mut state, &request);
        })
        .is_some()
        {
            crate::window::apply_window_options(window_id, &request.window);
            if !request.behind {
                let _ = crate::window::main::focus_window(window_id);
            }
            watch_existing_window(window_id, ready);
            return;
        }
    }

    let mut files = request.files.iter();
    let first = files
        .next()
        .map(crate::state::Document::resumed)
        .unwrap_or_default();
    let params = crate::window::CreateMainWindowConfigParams {
        directory: request.directory,
        initial_files: files.cloned().collect(),
        focused: !request.behind,
        ..Default::default()
    }
    .with_window_options(&request.window);

    watch_new_window(ready);
    crate::window::create_main_window_sync(desktop, first, params);
}

/// Hold the launch until `window_id` next finishes drawing what the request
/// left it showing.
///
/// The window is already open and has no reason to notice that anything now
/// waits on it, so it is told.
fn watch_existing_window(window_id: WindowId, ready: Option<quietmark_lsp::Responder>) {
    let Some(ready) = ready else {
        return;
    };
    let file = crate::window::main::get_window_state(window_id).and_then(|state| {
        state
            .document
            .peek()
            .file()
            .map(std::path::Path::to_path_buf)
    });
    ready::await_window(window_id, file, ready);
    let _ = crate::events::REPORT_READY_IN_WINDOW.send(window_id);
}

/// Hold the launch until the window about to be created finishes drawing.
///
/// Must be called before the window is asked for: the window claims what is
/// waiting as it mounts, and a signal parked afterwards would be claimed by
/// nothing until some later window happened to appear.
fn watch_new_window(ready: Option<quietmark_lsp::Responder>) {
    if let Some(ready) = ready {
        ready::await_new_window(ready);
    }
}

fn apply_open_request_to_state(state: &mut crate::state::AppState, request: &OpenRequest) {
    if let Some(directory) = request.directory.as_ref() {
        state.add_root(directory);
    }
    for file in &request.files {
        state.open_file(file);
    }
}

fn reopen_with_behavior(
    desktop: &std::rc::Rc<dioxus::desktop::DesktopService>,
    behavior: Option<crate::config::FileOpenBehavior>,
    behind: bool,
    window: quietmark_lsp::WindowOptions,
    ready: Option<quietmark_lsp::Responder>,
) {
    // A reopen asks for the app to come forward, which is the one thing
    // `--behind` refuses to do: every window, visible or hidden, is left
    // exactly as it is — unless it also asked for a theme,
    // which is a request to change a window rather than to look at it, and
    // is carried out below without anything being brought forward.
    if behind && window.theme.is_none() {
        return;
    }

    // `new_window` means a window of its own whether or not any path was
    // named. Asking the selector would answer `None` here — the same answer
    // it gives when no window is suitable — and the fallbacks below would
    // then raise an existing window instead, which is the opposite of what
    // was asked for.
    if behavior == Some(crate::config::FileOpenBehavior::NewWindow) {
        return open_blank_window(desktop, !behind, &window, ready);
    }

    let target_window = match behavior {
        Some(behavior) => select_target_window_with_behavior(behavior),
        None => select_target_window(),
    };
    let ready = match target_window {
        Some(window_id) => match reopen_visible_window(window_id, behind, &window, ready) {
            Ok(()) => return,
            Err(ready) => ready,
        },
        None => ready,
    };

    // Nothing visible to act on, and `--behind` is the promise not to make
    // something appear: raising the hidden window would put the app in front
    // of whatever the user is working in, and creating one would leave them
    // with a window they never asked to see.
    if behind {
        tracing::debug!(
            "Nothing visible to apply a --behind request to; leaving every window as it is"
        );
        return;
    }

    if crate::window::main::show_and_focus_hidden_window() {
        return adopt_reshown_window(&window, ready);
    }

    open_blank_window(desktop, true, &window, ready);
}

/// Apply `window` to the visible `window_id` and bring it forward, unless the
/// request is `--behind`. Hands `ready` back when the window would not take
/// focus, so the caller can try something else.
fn reopen_visible_window(
    window_id: WindowId,
    behind: bool,
    window: &quietmark_lsp::WindowOptions,
    ready: Option<quietmark_lsp::Responder>,
) -> Result<(), Option<quietmark_lsp::Responder>> {
    crate::window::apply_window_options(window_id, window);
    if behind || crate::window::main::focus_window(window_id) {
        watch_existing_window(window_id, ready);
        Ok(())
    } else {
        Err(ready)
    }
}

/// Finish a reopen on the hidden window that was just shown again (e.g.,
/// MainApp with WindowHides): it is the one the request is for, and it is the
/// one now focused.
fn adopt_reshown_window(
    window: &quietmark_lsp::WindowOptions,
    ready: Option<quietmark_lsp::Responder>,
) {
    if let Some(window_id) = crate::window::main::get_last_focused_window() {
        crate::window::apply_window_options(window_id, window);
        watch_existing_window(window_id, ready);
    }
}

/// Open a window on the welcome page, laid out as `window` asks.
fn open_blank_window(
    desktop: &std::rc::Rc<dioxus::desktop::DesktopService>,
    focused: bool,
    window: &quietmark_lsp::WindowOptions,
    ready: Option<quietmark_lsp::Responder>,
) {
    let params = crate::window::CreateMainWindowConfigParams {
        focused,
        ..Default::default()
    }
    .with_window_options(window);
    watch_new_window(ready);
    crate::window::create_main_window_sync(desktop, crate::state::Document::default(), params);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[tokio::test]
    async fn test_a_wake_sent_before_any_window_waits_is_kept_for_it() {
        notify_waiting_window();

        tokio::time::timeout(std::time::Duration::from_secs(1), main_thread_wanted())
            .await
            .expect("the wake was lost because no window was waiting yet");
    }

    #[test]
    fn test_event_queue_fifo_ordering() {
        // Drain any leftover events from other tests (global static is shared)
        drain_events();

        push_event(OpenEvent::Open(OpenRequest {
            files: vec![PathBuf::from("/first.md")],
            directory: None,
            behavior: None,
            behind: false,
            window: Default::default(),
        }));
        push_event(OpenEvent::Open(OpenRequest {
            files: Vec::new(),
            directory: Some(PathBuf::from("/second")),
            behavior: None,
            behind: false,
            window: Default::default(),
        }));
        push_event(OpenEvent::Reopen {
            behavior: None,
            behind: false,
            window: Default::default(),
        });

        // try_pop_first_event returns FIFO order
        let first = try_pop_first_event();
        assert!(matches!(
            first,
            Some(OpenEvent::Open(OpenRequest { files, directory: None, .. }))
            if files == vec![PathBuf::from("/first.md")]
        ));

        // drain_events returns remaining in FIFO order
        let remaining = drain_events();
        assert_eq!(remaining.len(), 2);
        assert!(matches!(
            &remaining[0].call,
            quietmark_lsp::Call::Apply { event: OpenEvent::Open(OpenRequest { files, directory: Some(directory), .. }), .. }
            if files.is_empty() && directory == Path::new("/second")
        ));
        assert!(matches!(
            &remaining[1].call,
            quietmark_lsp::Call::Apply {
                event: OpenEvent::Reopen {
                    behavior: None,
                    behind: false,
                    ..
                },
                ..
            }
        ));

        // Queue is empty after drain
        assert!(try_pop_first_event().is_none());
        assert!(drain_events().is_empty());
    }

    #[test]
    fn a_launch_alone_becomes_the_app() {
        let claim = settle(
            || SendResult::NoExistingInstance,
            || Ok::<_, ()>("server"),
            || {},
        );
        assert!(matches!(claim, Ok(Claim::Primary("server"))));
    }

    #[test]
    fn a_launch_that_lost_the_race_hands_its_document_to_the_winner() {
        let sends = std::cell::Cell::new(0);
        let claim = settle(
            || {
                sends.set(sends.get() + 1);
                match sends.get() {
                    1 | 2 => SendResult::NoExistingInstance,
                    _ => SendResult::Applied { ready: false },
                }
            },
            || Err::<(), _>("taken"),
            || {},
        );

        assert!(matches!(
            claim,
            Ok(Claim::HandedOver(SendResult::Applied { ready: false }))
        ));
        assert_eq!(sends.get(), 3);
    }

    #[test]
    fn a_request_that_went_out_is_never_sent_again() {
        let claim = settle(
            || SendResult::Unanswered,
            || -> Result<(), ()> { panic!("the running instance has it") },
            || {},
        );
        assert!(matches!(
            claim,
            Ok(Claim::HandedOver(SendResult::Unanswered))
        ));
    }

    #[test]
    fn a_name_that_can_never_be_claimed_ends_the_launch() {
        let claim = settle(
            || SendResult::NoExistingInstance,
            || Err::<(), _>("denied"),
            || {},
        );
        assert_eq!(claim.err(), Some("denied"));
    }
}
