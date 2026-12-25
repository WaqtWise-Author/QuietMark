use dioxus::core::Runtime;
use dioxus::desktop::tao::window::WindowId;
use dioxus::desktop::{
    Config, DesktopService, WeakDesktopContext, WindowBuilder, WindowCloseBehaviour,
};
use dioxus::prelude::*;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::{Rc, Weak};

use quietmark_lsp::WindowKey;

use crate::state::AppState;

use crate::assets::{main_head, with_asset_protocol};
use crate::components::app::{App, AppProps};
use crate::state::Document;
use crate::theme::Theme;

use super::icon;
use super::index::build_custom_index;
use super::settings;

/// Create base window config from parameters
/// This config can be further customized with .with_menu(), .with_custom_event_handler(), etc.
pub fn create_main_window_config(params: &CreateMainWindowConfigParams) -> Config {
    with_asset_protocol(Config::new())
        .with_window(icon::apply_app_icon(super::chrome::borderless(
            WindowBuilder::new()
                .with_title("Quiet Mark")
                .with_theme(Some(super::native_theme(params.theme)))
                .with_maximized(true)
                .with_focused(params.focused),
        )))
        // Add main style in config. Otherwise the style takes time to load and
        // the window appears unstyled for a brief moment.
        .with_custom_head(main_head())
        // Use a custom index to set the initial theme correctly
        .with_custom_index(build_custom_index(params.theme))
}

/// Parameters for creating a new main window
pub struct CreateMainWindowConfigParams {
    pub directory: Option<PathBuf>, // Auto-detect from the document's file if None
    /// Temporary roots the new window starts with, beside the places.
    ///
    /// Empty for a window opened fresh; a duplicate carries the roots the
    /// window it came from had wandered into. When it is non-empty it stands
    /// in for `directory`, which names a single root.
    pub temps: Vec<PathBuf>,
    /// Additional files opened as tabs in this same window.
    pub initial_files: Vec<PathBuf>,
    /// Source tab is removed only once the destination App has mounted.
    pub transferred_from: Option<(WindowId, crate::tabs::TabId)>,
    /// The heading of the document to open at, for a link that names one.
    pub scroll_fragment: Option<String>,
    pub theme: Theme, // The enum: Auto/Light/Dark
    pub sidebar_pinned: bool,
    pub sidebar_width: f64,
    pub sidebar_zoom_level: f64,
    pub zoom_level: f64,
    /// Take the keyboard focus once the window exists. `quietmark --behind` clears
    /// it so the window can appear without interrupting what the user is doing.
    pub focused: bool,
}

impl CreateMainWindowConfigParams {
    /// Get default params from preferences
    /// Directory is empty unless a session or explicit open provides a folder.
    pub fn from_preferences(is_first_window: bool) -> Self {
        let directory_pref = settings::get_directory_preference(is_first_window);
        let theme_pref = settings::get_theme_preference();
        let sidebar_pref = settings::get_sidebar_preference();
        let zoom_pref = settings::get_zoom_preference();

        Self {
            directory: directory_pref.directory,
            temps: Vec::new(),
            initial_files: Vec::new(),
            transferred_from: None,
            scroll_fragment: None,
            theme: theme_pref.theme,
            sidebar_pinned: sidebar_pref.pinned,
            sidebar_width: sidebar_pref.width,
            sidebar_zoom_level: sidebar_pref.zoom_level,
            zoom_level: zoom_pref.zoom_level,
            focused: true,
        }
    }

    /// Only theme is applied. Legacy IPC geometry cannot override maximized startup.
    pub fn with_window_options(mut self, options: &quietmark_lsp::WindowOptions) -> Self {
        if let Some(theme) = options.theme {
            self.theme = crate::theme::fixed_theme(theme);
        }
        self
    }
}

impl Default for CreateMainWindowConfigParams {
    fn default() -> Self {
        let is_first_window = !has_any_main_windows();
        Self::from_preferences(is_first_window)
    }
}

/// The state and owning Dioxus scope of an existing reader. Tao callbacks
/// run on the main thread but not necessarily inside a Dioxus runtime. A
/// different reader's component may also be active during tab detachment.
#[derive(Clone)]
struct RegisteredReader {
    state: AppState,
    runtime: Weak<Runtime>,
    scope: ScopeId,
}

impl RegisteredReader {
    fn capture(state: AppState) -> Self {
        let runtime = Runtime::current();
        Self {
            state,
            scope: runtime.current_scope_id(),
            runtime: Rc::downgrade(&runtime),
        }
    }

    fn with_state<T>(&self, apply: impl FnOnce(AppState) -> T) -> Option<T> {
        let runtime = self.runtime.upgrade()?;
        Some(runtime.in_scope(self.scope, || apply(self.state)))
    }
}

thread_local! {
    static MAIN_WINDOWS: RefCell<Vec<WeakDesktopContext>> = const { RefCell::new(Vec::new()) };
    static LAST_FOCUSED_WINDOW: RefCell<Option<WindowId>> = const { RefCell::new(None) };
    static WINDOW_STATES: RefCell<HashMap<WindowId, RegisteredReader>> = RefCell::new(HashMap::new());
    /// What a window is called on the wire.
    static WINDOW_KEYS: RefCell<HashMap<WindowId, WindowKey>> = RefCell::new(HashMap::new());
    /// Never goes back, so a key never names a second window.
    static NEXT_WINDOW_KEY: Cell<u32> = const { Cell::new(1) };
}

/// The window a client named, if it is still open.
pub fn window_for_key(key: WindowKey) -> Option<WindowId> {
    WINDOW_KEYS.with(|keys| {
        keys.borrow()
            .iter()
            .find_map(|(window_id, named)| (*named == key).then_some(*window_id))
    })
}

/// What this window is called on the wire, if it has been named.
///
/// Does not assign one: asking about a window that is gone would otherwise
/// put a dead id back in the table and spend a number for nothing.
pub fn window_key_of(window_id: WindowId) -> Option<WindowKey> {
    WINDOW_KEYS.with(|keys| keys.borrow().get(&window_id).copied())
}

/// What this window is called on the wire, assigning a name if it has none.
pub fn window_key(window_id: WindowId) -> WindowKey {
    if let Some(key) = WINDOW_KEYS.with(|keys| keys.borrow().get(&window_id).copied()) {
        return key;
    }
    let key = WindowKey(NEXT_WINDOW_KEY.with(|next| {
        let value = next.get();
        next.set(value + 1);
        value
    }));
    WINDOW_KEYS.with(|keys| keys.borrow_mut().insert(window_id, key));
    key
}

fn forget_window_key(window_id: WindowId) {
    WINDOW_KEYS.with(|keys| keys.borrow_mut().remove(&window_id));
}

/// List all active (upgraded) main window contexts
pub fn list_main_windows() -> Vec<Rc<DesktopService>> {
    MAIN_WINDOWS.with(|windows| {
        windows
            .borrow()
            .iter()
            .filter_map(|w| w.upgrade())
            .collect()
    })
}

/// List all visible main window handles
///
/// Returns window handles for all visible main windows.
/// Callers can access window properties (id, title, position, size) via the handle.
pub fn list_visible_main_windows() -> Vec<Rc<DesktopService>> {
    list_main_windows()
        .into_iter()
        .filter(|ctx| ctx.window.is_visible())
        .collect()
}

/// Whether this window is one anybody can see.
///
/// With `WindowCloseBehaviour::WindowHides` a closed window is still in
/// `MAIN_WINDOWS` with its state intact, so "still registered" is not the
/// same question.
pub fn is_visible_main_window(window_id: WindowId) -> bool {
    list_visible_main_windows()
        .iter()
        .any(|context| context.window.id() == window_id)
}

pub fn register_main_window(handle: WeakDesktopContext) {
    // A window that never takes the focus never reports one, so seed
    // `LAST_FOCUSED_WINDOW` with the first window that registers. Without it
    // a window opened behind the frontmost app is invisible to
    // `FileOpenBehavior::LastFocused` and to reopen handling, both of which
    // would then create a duplicate window instead of reusing this one.
    if let Some(context) = handle.upgrade() {
        LAST_FOCUSED_WINDOW.with(|last| {
            let mut last = last.borrow_mut();
            if last.is_none() {
                *last = Some(context.window.id());
            }
        });
    }

    MAIN_WINDOWS.with(|windows| {
        let mut windows = windows.borrow_mut();
        windows.retain(|w| w.upgrade().is_some());
        if !windows.iter().any(|w| w.ptr_eq(&handle)) {
            windows.push(handle);
        }
    });
}

/// Checks if there are any visible main windows.
///
/// Note: With WindowCloseBehaviour::WindowHides, closed windows remain in memory
/// with valid weak references but are not visible. We must check visibility to
/// avoid sending events (e.g., FILE_OPEN_BROADCAST) to hidden windows, which would
/// be invisible to users.
pub fn has_any_main_windows() -> bool {
    !list_visible_main_windows().is_empty()
}

/// Put `window` in front of the reader. Focus is refused to a window that is
/// minimized, so one that is comes back first, at the size it had.
pub(super) fn bring_forward(window: &dioxus::desktop::tao::window::Window) {
    if window.is_minimized() {
        window.set_minimized(false);
    }
    window.set_focus();
}

/// Focus a specific window by its ID
/// Returns true if the window was found and focused
///
/// Also updates `LAST_FOCUSED_WINDOW` so that `get_last_focused_window()`
/// returns the correct value for intersection priority.
pub fn focus_window(window_id: WindowId) -> bool {
    list_main_windows()
        .into_iter()
        .find(|ctx| ctx.window.id() == window_id)
        .map(|ctx| {
            bring_forward(&ctx.window);
            update_last_focused_window(window_id);
            true
        })
        .unwrap_or(false)
}

/// Show and focus the first hidden main window (typically the MainApp window)
///
/// Returns true if a hidden window was found and shown, false otherwise.
/// This is used when handling reopen events (e.g., dock clicks) to restore
/// hidden windows instead of creating new ones.
pub fn show_and_focus_hidden_window() -> bool {
    let all_windows = list_main_windows();
    let visible_window_ids: std::collections::HashSet<WindowId> = list_visible_main_windows()
        .iter()
        .map(|ctx| ctx.window.id())
        .collect();

    all_windows
        .into_iter()
        .find(|ctx| !visible_window_ids.contains(&ctx.window.id()))
        .map(|ctx| {
            ctx.window.set_visible(true);
            bring_forward(&ctx.window);
            update_last_focused_window(ctx.window.id());
            true
        })
        .unwrap_or(false)
}

pub fn close_all_main_windows() {
    let windows = list_main_windows();
    windows.iter().for_each(|w| w.close());
    // Do not clear MAIN_WINDOWS: the MainApp window is configured with
    // WindowCloseBehaviour::WindowHides, so close() will typically hide it
    // instead of destroying it, while other windows may be destroyed on close.
    // Dead entries are pruned naturally by register_main_window().
}

/// Shutdown all app windows and allow the event loop to exit.
///
/// This is intended for app-level termination (e.g. SIGINT/SIGTERM). It differs
/// from `close_all_main_windows()` by forcing all main windows to use
/// `WindowCloseBehaviour::WindowCloses` so the hidden MainApp window is actually
/// destroyed and the process can exit on last window close.
pub fn shutdown_all_windows() -> usize {
    super::child::close_all_child_windows();

    let windows = list_main_windows();
    windows.iter().for_each(|w| {
        w.set_close_behavior(WindowCloseBehaviour::WindowCloses);
        w.close();
    });
    windows.len()
}

// ============================================================================
// Shared helpers for window creation (used by both sync and async paths)
// ============================================================================

pub(crate) fn resolve_directory(
    params_directory: Option<PathBuf>,
    document: &Document,
) -> Option<PathBuf> {
    params_directory.or_else(|| {
        document
            .file()
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
    })
}

/// Build VirtualDom and Config for a new main window.
fn build_window_dom_and_config(
    document: Document,
    mut params: CreateMainWindowConfigParams,
) -> (VirtualDom, Config) {
    let temps = if params.temps.is_empty() {
        resolve_directory(params.directory.take(), &document)
            .into_iter()
            .collect()
    } else {
        std::mem::take(&mut params.temps)
    };

    let dom = VirtualDom::new_with_props(
        App,
        AppProps {
            document,
            initial_files: std::mem::take(&mut params.initial_files),
            transferred_from: params.transferred_from,
            scroll_fragment: params.scroll_fragment.take(),
            temps,
            theme: params.theme,
            sidebar_pinned: params.sidebar_pinned,
            sidebar_width: params.sidebar_width,
            sidebar_zoom_level: params.sidebar_zoom_level,
            zoom_level: params.zoom_level,
        },
    );

    // with_menu(None) prevents child window from taking over the main window's menu
    let config = create_main_window_config(&params).with_menu(None);

    (dom, config)
}

// ============================================================================
// Synchronous (fire-and-forget) window creation
// ============================================================================

/// Create a new main window synchronously (fire-and-forget).
///
/// The window is created by the Tao event loop on the next iteration.
/// The App component self-registers via `register_main_window()`.
///
/// IMPORTANT: Must be called on the main thread (event loop thread).
pub fn create_main_window_sync(
    desktop: &Rc<DesktopService>,
    document: Document,
    params: CreateMainWindowConfigParams,
) {
    let (dom, config) = build_window_dom_and_config(document, params);

    // Fire-and-forget: PendingDesktopContext is dropped, but window still gets created.
    // new_window() synchronously pushes PendingWebview and sends NewWindow event.
    let _pending = desktop.new_window(dom, config);
}

/// Get any live main window's DesktopService.
///
/// Used to access `new_window()` from outside Dioxus component context
/// (e.g., from `with_custom_event_handler`). All DesktopService instances
/// share the same `SharedContext`, so any window works.
pub fn get_any_main_window() -> Option<Rc<DesktopService>> {
    MAIN_WINDOWS.with(|windows| windows.borrow().iter().find_map(|w| w.upgrade()))
}

/// Remember the reader the user was in last. Preferences or a picture taking
/// the focus counts for the reader it was opened from, since what is asked of
/// the last focused window is asked of a reader.
pub fn update_last_focused_window(window_id: WindowId) {
    let reader = super::child::resolve_to_parent_window(window_id);
    LAST_FOCUSED_WINDOW.with(|last| *last.borrow_mut() = Some(reader));
}

/// Apply a requested theme to an existing reader; ignore legacy geometry.
pub fn apply_window_options(window_id: WindowId, options: &quietmark_lsp::WindowOptions) {
    if let Some(theme) = options.theme {
        let _ = with_window_state(window_id, |state| {
            let mut current_theme = state.current_theme;
            current_theme.set(crate::theme::fixed_theme(theme));
        });
    }
}

// ============================================================================
// WindowId → AppState mapping
// ============================================================================

/// Register AppState for a window.
/// Called when a window is created to enable direct state access.
pub fn register_window_state(window_id: WindowId, state: AppState) {
    let reader = RegisteredReader::capture(state);
    WINDOW_STATES.with(|states| {
        states.borrow_mut().insert(window_id, reader);
    });
    // Named here rather than on first use, so keys run in the order the
    // windows opened.
    let _ = window_key(window_id);
}

/// Unregister AppState when window closes.
/// Called in use_drop to clean up the mapping.
pub fn unregister_window_state(window_id: WindowId) {
    WINDOW_STATES.with(|states| {
        states.borrow_mut().remove(&window_id);
    });
    forget_window_key(window_id);
}

/// Get AppState by WindowId.
///
/// Windows are registered via `register_window_state()` during App component
/// initialization (in `use_context_provider`), and automatically unregistered
/// via `unregister_window_state()` when the window closes (in `use_drop`).
///
/// Returns None if the window is not registered in the WINDOW_STATES mapping.
pub fn get_window_state(window_id: WindowId) -> Option<AppState> {
    WINDOW_STATES.with(|states| states.borrow().get(&window_id).map(|reader| reader.state))
}

/// Execute UI work in the target reader's own runtime and component scope.
/// Do not retain the registry borrow while invoking application code.
pub(crate) fn with_window_state<T>(
    window_id: WindowId,
    apply: impl FnOnce(AppState) -> T,
) -> Option<T> {
    let reader = WINDOW_STATES.with(|states| states.borrow().get(&window_id).cloned())?;
    reader.with_state(apply)
}

/// Get the last focused window's AppState.
///
/// This provides O(1) access to the last focused window's state via the
/// WINDOW_STATES mapping, enabling direct reads from AppState Signals.
///
/// Returns None if no window is focused or if the window is not registered.
pub fn get_last_focused_window_state() -> Option<AppState> {
    get_last_focused_window().and_then(get_window_state)
}

pub(crate) fn get_last_focused_window() -> Option<WindowId> {
    LAST_FOCUSED_WINDOW.with(|last| *last.borrow())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registered_reader_restores_its_scope_outside_and_across_runtimes() {
        fn app() -> Element {
            rsx! {}
        }

        let mut source = VirtualDom::new(app);
        source.rebuild_in_place();
        let source_reader = source.in_scope(ScopeId::APP, || {
            provide_context("source reader");
            RegisteredReader::capture(AppState::default())
        });
        let mut other = VirtualDom::new(app);
        other.rebuild_in_place();
        let other_reader = other.in_scope(ScopeId::APP, || {
            provide_context("other reader");
            RegisteredReader::capture(AppState::default())
        });

        // Simulate the native event loop, which has no active runtime.
        assert_eq!(
            source_reader.with_state(|_| consume_context::<&'static str>()),
            Some("source reader")
        );
        // Simulate a destination tab acknowledging transfer to its source.
        other_reader
            .with_state(|_| {
                assert_eq!(consume_context::<&'static str>(), "other reader");
                source_reader
                    .with_state(|mut state| {
                        assert_eq!(consume_context::<&'static str>(), "source reader");
                        // The global-signal operation used by show_active_tab.
                        crate::components::content::close_context_menu();
                        state.reload_document();
                    })
                    .expect("source runtime remains live");
                assert_eq!(consume_context::<&'static str>(), "other reader");
            })
            .expect("other runtime remains live");
        assert_eq!(
            source_reader.with_state(|state| *state.reload_trigger.peek()),
            Some(1)
        );
        assert_eq!(
            other_reader.with_state(|state| *state.reload_trigger.peek()),
            Some(0)
        );
    }

    /// Params that name nothing, so a test can see exactly what an option
    /// changed and what it left alone.
    fn blank_params() -> CreateMainWindowConfigParams {
        CreateMainWindowConfigParams {
            directory: None,
            temps: Vec::new(),
            initial_files: Vec::new(),
            transferred_from: None,
            scroll_fragment: None,
            theme: Theme::Auto,
            sidebar_pinned: false,
            sidebar_width: 280.0,
            sidebar_zoom_level: 1.0,
            zoom_level: 1.0,
            focused: true,
        }
    }

    #[test]
    fn test_resolve_directory_none_when_no_config_and_no_file() {
        // Blank config (no explicit directory) with no document must yield
        // None so the sidebar shows its empty state instead of scanning an
        // arbitrary directory such as the user's home.
        let document = Document::default();
        assert_eq!(resolve_directory(None, &document), None);
    }

    #[test]
    fn test_resolve_directory_uses_explicit_directory() {
        let document = Document::default();
        let explicit = PathBuf::from("/explicit/dir");
        assert_eq!(
            resolve_directory(Some(explicit.clone()), &document),
            Some(explicit)
        );
    }

    #[test]
    fn test_resolve_directory_falls_back_to_opened_file_parent() {
        // Opening a file explicitly (no configured directory) roots the sidebar
        // at the file's parent directory.
        let document = Document::new(PathBuf::from("/some/project/README.md"));
        assert_eq!(
            resolve_directory(None, &document),
            Some(PathBuf::from("/some/project"))
        );
    }

    #[test]
    fn test_resolve_directory_prefers_explicit_over_file_parent() {
        let document = Document::new(PathBuf::from("/some/project/README.md"));
        let explicit = PathBuf::from("/explicit/dir");
        assert_eq!(
            resolve_directory(Some(explicit.clone()), &document),
            Some(explicit)
        );
    }

    #[test]
    fn legacy_geometry_does_not_change_reader_defaults() {
        let params = blank_params().with_window_options(&quietmark_lsp::WindowOptions {
            size: Some(quietmark_lsp::WindowExtent {
                width: 320,
                height: 240,
            }),
            position: Some(quietmark_lsp::WindowPoint { x: -500, y: 400 }),
            ..Default::default()
        });
        assert_eq!(params.theme, Theme::Auto);
        assert!(params.focused);
        assert_eq!(params.zoom_level, 1.0);
        assert_eq!(params.sidebar_width, 280.0);
    }

    #[test]
    fn legacy_window_options_only_override_theme() {
        let params = blank_params().with_window_options(&quietmark_lsp::WindowOptions {
            size: Some(quietmark_lsp::WindowExtent {
                width: 1400,
                height: 920,
            }),
            position: Some(quietmark_lsp::WindowPoint { x: 120, y: 64 }),
            theme: Some(Theme::Dark),
        });
        assert_eq!(params.theme, Theme::Dark);
    }
}
