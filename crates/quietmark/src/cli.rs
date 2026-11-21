use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CliOpenMode {
    /// Use the fixed default: reuse a visible reader.
    Config,
    LastFocused,
    NewWindow,
}

impl CliOpenMode {
    pub(crate) fn to_file_open_behavior(self) -> Option<crate::config::FileOpenBehavior> {
        match self {
            Self::Config => None,
            Self::LastFocused => Some(crate::config::FileOpenBehavior::LastFocused),
            Self::NewWindow => Some(crate::config::FileOpenBehavior::NewWindow),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CliInvocation {
    pub paths: Vec<PathBuf>,
    pub directory: Option<PathBuf>,
    pub open_mode: CliOpenMode,
    /// Open without activating QuietMark, leaving the keyboard focus where it is.
    pub behind: bool,
    /// Theme asked for by this invocation, for the window it
    /// lands in. Empty when the invocation asked for none of them.
    pub window: quietmark_lsp::WindowOptions,
    /// Return only once the target window has drawn the document, rather
    /// than as soon as the request is handed over.
    pub wait_ready: bool,
}

/// Fixed desktop mode; Auto remains accepted only for old launch scripts.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum ThemeArg {
    #[value(alias = "system", hide = true)]
    Auto,
    Light,
    Dark,
}
impl From<ThemeArg> for crate::config::Theme {
    fn from(theme: ThemeArg) -> Self {
        match theme {
            ThemeArg::Auto => Self::Auto,
            ThemeArg::Light => Self::Light,
            ThemeArg::Dark => Self::Dark,
        }
    }
}
