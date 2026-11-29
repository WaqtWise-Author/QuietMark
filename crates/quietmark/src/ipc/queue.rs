//! The bridge between the IPC thread and the main thread: a queue of
//! events waiting to be applied, and the shutdown flags a termination
//! signal sets for the main thread to act on.

use super::OpenEvent;
use parking_lot::Mutex;
use quietmark_lsp::{AppliedResult, Call, Responder};
use std::collections::VecDeque;

use std::sync::OnceLock;

// ============================================================================
// IPC Event Queue — thread-safe queue for IPC → main thread communication
// ============================================================================

static IPC_EVENT_QUEUE: OnceLock<Mutex<VecDeque<QueuedEvent>>> = OnceLock::new();

fn get_event_queue() -> &'static Mutex<VecDeque<QueuedEvent>> {
    IPC_EVENT_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

/// A request on its way to the main thread, and the peer waiting on it.
///
/// The responder rides beside the call rather than inside it because who is
/// waiting is the connection's business: the same call means the same thing
/// whether it came over a socket or from this process's own command line.
/// A request with no peer — the app's own startup event — carries `None`.
pub struct QueuedEvent {
    pub call: Call,
    pub responder: Option<Responder>,
}

/// Push an event this process asked for itself. Thread-safe.
///
/// Nobody is waiting on it: it came from this launch's own command line,
/// and this launch is the app.
pub fn push_event(event: OpenEvent) {
    push_queued_event(QueuedEvent {
        call: Call::Apply {
            event,
            wait_ready: false,
        },
        responder: None,
    });
}

/// Push a request together with the peer waiting for its answer.
pub fn push_queued_event(queued: QueuedEvent) {
    get_event_queue().lock().push_back(queued);
}

/// Pop the first event from the queue (for initial event in MainApp).
///
/// Normally this is what the launch itself asked for and nothing waits on
/// it. But the IPC server starts listening before the launch queues its own
/// event, so a second launch can slip in ahead of it and have its request
/// become the first window's. That launch is owed an answer, and which
/// answer depends on what it asked: a launch waiting for a window has its
/// responder parked for the window this event is about to build, and one
/// that is not waiting is answered now — holding its connection open for a
/// draw it never asked about would time it out for nothing.
pub fn try_pop_first_event() -> Option<OpenEvent> {
    let mut queue = get_event_queue().lock();

    // This path can only answer with what a window opening amounts to, so a
    // query or a move is left where it is for the main thread's next turn
    // rather than stranded here.
    if !matches!(queue.front()?.call, Call::Apply { .. }) {
        return None;
    }

    let mut queued = queue.pop_front()?;
    drop(queue);

    if let Some(responder) = queued.responder.take() {
        if queued.call.wait_ready() {
            super::ready::await_new_window(responder);
        } else {
            responder.ok(AppliedResult { ready: false });
        }
    }
    match queued.call {
        Call::Apply { event, .. } => Some(event),
        other => unreachable!("only an Apply is taken here, got {other:?}"),
    }
}

/// Drain all pending events from the IPC queue.
pub(super) fn drain_events() -> VecDeque<QueuedEvent> {
    std::mem::take(&mut *get_event_queue().lock())
}
