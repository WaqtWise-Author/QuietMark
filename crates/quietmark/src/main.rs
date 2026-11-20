// Windows decides at link time whether a program owns a console, and neither
// answer suits both ways QuietMark is run — so the binary is built twice and the
// `windows-console` feature is the switch.
//
// Off, the default, is the GUI-subsystem build that `dx bundle` packages. A
// document opened from Explorer, a file association or the Start menu shows
// the window and nothing else; a console-subsystem image would put a command
// prompt behind it for as long as Quiet Mark runs.
//
// On is the console-subsystem build behind the single-file download, which is
// what people run from a terminal. Only for such an image does a shell wait
// for the program, allowing --wait-ready and meaningful exit codes.
#![cfg_attr(
    all(windows, not(feature = "windows-console")),
    windows_subsystem = "windows"
)]

use quietmark_lsp::{WindowExtent, WindowOptions, WindowPoint};
use clap::{Parser, ValueEnum};
use quietmark::cli::{parse_position, parse_size, CliInvocation, CliOpenMode, ThemeArg};
use std::path::PathBuf;

const VERSION: &str = concat!(
    env!("QUIETMARK_BUILD_VERSION"),
    " (",
    compile_time::datetime_str!(),
    ")",
);

#[derive(Debug, Clone, Copy, ValueEnum)]
enum OpenModeArg {
    /// Reuse a visible window on the cursor's current screen
    Screen,
    /// Always create a new window
    New,
}

/// Quiet Mark — focused Markdown reading
#[derive(Parser, Debug)]
#[command(
    version = VERSION,
    about,
    long_about = "Quiet Mark — focused Markdown reading\n\n\
        A desktop app for reading Markdown, locally and offline.\n\n\
        Quiet Mark runs as a single instance — if already running, paths are sent\n\
        to the existing process instead of launching a new one.\n\n\
        --position, --size and --theme apply to the window --open selects,\n\
        whether that window is reused or created, and whether or not any\n\
        paths were named; --wait-ready then holds the command until that\n\
        window has drawn what it was given.",
    after_long_help = "Examples:\n\
        \x20 quietmark                     Launch Quiet Mark (shows welcome screen)\n\
        \x20 quietmark README.md           Open a specific file\n\
        \x20 quietmark --open=screen README.md\n\
        \x20 quietmark --open=new README.md\n\
        \x20 quietmark --behind README.md  Open without taking the focus\n\
        \x20 quietmark --directory=. README.md\n\
        \x20 quietmark --position=120,120 --size=1400,920 README.md\n\
        \x20 quietmark --theme=light --wait-ready README.md\n\
        \x20 quietmark --open=new --position=80,64 --size=1400,920 --theme=dark --wait-ready\n\
        \x20 quietmark docs/               Open a directory in the file explorer\n\
        \x20 quietmark file1.md file2.md   Open each file in its own window\n\
        \x20 quietmark --version           Show the build version",
)]
struct Cli {
    /// Open target selection mode (default: use fileOpen setting from config.json)
    #[arg(long, value_enum)]
    open: Option<OpenModeArg>,
    /// Open without activating QuietMark, leaving the focus where it is
    #[arg(long)]
    behind: bool,
    /// Root directory for the file explorer sidebar
    #[arg(long)]
    directory: Option<PathBuf>,
    /// Place the window at these screen coordinates, as X,Y
    #[arg(long, value_name = "X,Y", value_parser = parse_position, allow_hyphen_values = true)]
    position: Option<WindowPoint>,
    /// Give the window this size, as WIDTH,HEIGHT
    #[arg(long, value_name = "WIDTH,HEIGHT", value_parser = parse_size)]
    size: Option<WindowExtent>,
    /// Theme for this invocation, overriding the configured one
    #[arg(long, value_enum)]
    theme: Option<ThemeArg>,
    /// Return only once the window has drawn the document.
    ///
    /// Exits non-zero if it does not draw in time, so a script can tell the
    /// difference rather than photographing a blank window.
    ///
    /// Applies when QuietMark is already running and this invocation hands its
    /// request over. A launch that starts QuietMark itself becomes the app and
    /// runs until it is quit, with or without this flag.
    #[arg(long)]
    wait_ready: bool,
    /// Files or directories to open
    #[arg()]
    paths: Vec<PathBuf>,
}

/// Hide the console window of a launch that came from no terminal.
///
/// The optional console-subsystem build can also be double-clicked instead
/// of being started from a terminal.
/// Windows gives such a launch a console of its own, and leaves its window on
/// screen behind the document for as long as Quiet Mark runs.
///
/// A console holding no other process is exactly that launch: a terminal's
/// console holds the shell as well, and its window is the terminal the reader
/// is working in. The window is hidden rather than the console freed, so the
/// standard handles stay valid — a diagnostic printed after a `FreeConsole`
/// is a panic rather than a message.
fn hide_unshared_console_window() {
    use windows_sys::Win32::System::Console::{GetConsoleProcessList, GetConsoleWindow};
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};

    // The call answers how many processes share the console, whatever the
    // buffer holds, so two slots are enough to tell "only QuietMark" from "more".
    let mut attached = [0u32; 2];
    if unsafe { GetConsoleProcessList(attached.as_mut_ptr(), attached.len() as u32) } != 1 {
        return;
    }

    let console = unsafe { GetConsoleWindow() };
    if !console.is_null() {
        unsafe { ShowWindow(console, SW_HIDE) };
    }
}

fn main() {
    hide_unshared_console_window();

    let cli = Cli::parse();

    let open_mode = match cli.open {
        Some(OpenModeArg::Screen) => CliOpenMode::CurrentScreen,
        Some(OpenModeArg::New) => CliOpenMode::NewWindow,
        None => CliOpenMode::Config,
    };

    let invocation = CliInvocation {
        paths: cli.paths,
        directory: cli.directory,
        open_mode,
        behind: cli.behind,
        window: WindowOptions {
            position: cli.position,
            size: cli.size,
            theme: cli.theme.map(quietmark_config::Theme::from),
        },
        wait_ready: cli.wait_ready,
    };

    if let quietmark::RunResult::HandedOver(status) = quietmark::run(invocation) {
        std::process::exit(status);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_can_open_a_markdown_path_containing_spaces() {
        let file = r"C:\My Notes\Chapter 1.md";
        let cli = Cli::try_parse_from(["quietmark.exe", file]).unwrap();
        assert_eq!(cli.paths, [PathBuf::from(file)]);
    }

    #[test]
    fn explorer_can_open_the_long_markdown_extension() {
        let file = r"C:\My Notes\Chapter 2.markdown";
        let cli = Cli::try_parse_from(["quietmark.exe", file]).unwrap();
        assert_eq!(cli.paths, [PathBuf::from(file)]);
    }

    #[test]
    fn help_describes_the_reader_without_removed_tools() {
        use clap::CommandFactory;
        let help = Cli::command().render_long_help().to_string();
        assert!(help.contains("--wait-ready"));
        assert!(help.contains("--theme"));
        assert!(!help.contains("MCP"));
        assert!(!help.contains("self-contained HTML"));
        assert!(!help.contains("COMMAND"));
    }
}
