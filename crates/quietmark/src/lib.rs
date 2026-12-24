#[cfg(not(all(target_os = "windows", target_arch = "x86_64", target_env = "msvc")))]
compile_error!("Quiet Mark supports Windows x64 only. Use x86_64-pc-windows-msvc.");

mod assets;
mod bookmarks;
mod cache;
pub mod cli;
mod components;
mod config;
mod document_link;
mod events;
mod files;
mod fuzzy;
mod highlight_color;
mod highlights;
mod history;
mod hooks;
pub mod ipc;
mod keybindings;
mod link_preview;
mod link_target;
mod markdown;
mod pinned_search;
mod reading_time;
mod roots;
mod scroll_anchor;
mod state;
mod tabs;
mod text;
mod theme;
pub mod utils;
mod visits;
mod watcher;
mod window;

use dioxus::desktop::tao::event::{Event, WindowEvent};
use tracing_subscriber::filter::EnvFilter;
use tracing_subscriber::prelude::*;

const DEFAULT_LOGLEVEL: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "info"
};

pub enum RunResult {
    /// A running instance took the request; exit with this status without
    /// starting anything.
    HandedOver(i32),
    Launched,
}

pub fn run(invocation: cli::CliInvocation) -> RunResult {
    // This comes before the handoff, not after it, because the
    // handoff is where a launch can fail: a secondary that reports nothing
    // is a secondary whose only diagnostics went to a subscriber that had
    // not been installed yet.
    init_tracing();

    // Hand the request to an existing instance, or become it. Only "nothing
    // is listening" and "the connection failed before anything was written"
    // leave this process free to go on and become primary; anything else
    // means the request is already with a live instance, and starting a
    // second app would either open the document twice or fail to bind.
    let server = match ipc::hand_over_or_claim(&invocation) {
        Ok(ipc::Claim::Primary(server)) => server,
        Ok(ipc::Claim::HandedOver(result)) => return report_handoff(&invocation, result),
        Err(error) => {
            // Running without a server would break the single-instance
            // guarantee, and nothing is open yet that could be lost.
            tracing::error!(%error, "Neither reached a running instance nor became one");
            eprintln!("quietmark: could not start: {error}");
            return RunResult::HandedOver(1);
        }
    };

    // Push CLI request to IPC event queue (MainApp will pop and apply it as initial state)
    //
    // A launch naming no path queues nothing, and the window opens on the
    // welcome page — unless it asked for a geometry or a theme, which the
    // first window has to be told about, and the event is how it is told.
    if let Some(request) = ipc::build_open_request(&invocation) {
        let event = ipc::OpenEvent::Open(request);
        tracing::debug!(?event, "Pushing CLI request to IPC event queue");
        ipc::push_event(event);
    } else if !invocation.window.is_empty() {
        let event = ipc::open_event_for_invocation(&invocation);
        tracing::debug!(?event, "Pushing CLI window options to IPC event queue");
        ipc::push_event(event);
    }

    // Accept connections from later launches. Only now, so that what this
    // launch was asked for is the first thing in the queue; one that came
    // meanwhile has been waiting on the name already claimed.
    ipc::start_ipc_server(server);

    // Clear stale WebView cache when build changes after an app upgrade
    cache::clear_stale_webview_cache_if_needed();

    // Pick up edits made to config.json outside the preferences window
    config::watch_config_files();

    // let menu = menu::build_menu();

    // Get window parameters for first window from preferences, with anything
    // this launch asked for laid over them.
    let params = window::CreateMainWindowConfigParams {
        focused: !invocation.behind,
        ..window::CreateMainWindowConfigParams::from_preferences(true)
    }
    .with_window_options(&invocation.window);

    let config = window::create_main_window_config(&params)
        .with_custom_event_handler(|event, _target| handle_app_event(event));

    let config = config.with_menu(None);

    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(components::main_app::MainApp);

    // Clean up IPC socket on normal exit
    ipc::cleanup_socket();
    RunResult::Launched
}

/// The exit status of a launch whose request went to a running instance.
fn report_handoff(invocation: &cli::CliInvocation, result: ipc::SendResult) -> RunResult {
    match result {
        ipc::SendResult::Applied { ready } if invocation.wait_ready && !ready => {
            eprintln!("quietmark: the window did not report a finished render in time");
            RunResult::HandedOver(1)
        }
        ipc::SendResult::Refused(error) => {
            eprintln!("quietmark: the running instance refused the request: {error}");
            RunResult::HandedOver(1)
        }
        ipc::SendResult::Unanswered => {
            eprintln!(
                "quietmark: handed the request over but got no answer; \
                 it may or may not have been carried out"
            );
            RunResult::HandedOver(1)
        }
        _ => RunResult::HandedOver(0),
    }
}

fn handle_app_event<T>(event: &Event<'_, T>) {
    match event {
        Event::WindowEvent {
            event: WindowEvent::Focused(true),
            window_id,
            ..
        } => {
            window::update_last_focused_window(*window_id);
        }
        Event::MainEventsCleared => {
            ipc::process_main_thread_tasks();
        }
        _ => {}
    }
}

fn init_tracing() {
    let env_filter_layer =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOGLEVEL));

    let fmt_layer = tracing_subscriber::fmt::layer()
        .pretty()
        .without_time()
        .with_target(false)
        .with_thread_ids(false)
        .with_file(true)
        .with_line_number(true);

    let registry = tracing_subscriber::registry()
        .with(env_filter_layer)
        .with(fmt_layer);

    registry.init();
}
