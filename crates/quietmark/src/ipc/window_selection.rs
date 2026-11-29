use crate::config::FileOpenBehavior;
use dioxus::desktop::tao::window::WindowId;

fn choose_open_target<T: Copy + Eq>(
    behavior: FileOpenBehavior,
    visible: &[T],
    last_focused: Option<T>,
) -> Option<T> {
    if behavior == FileOpenBehavior::NewWindow {
        return None;
    }
    // Legacy current_screen requests use the fixed last-focused policy too.
    last_focused
        .filter(|id| visible.contains(id))
        .or_else(|| visible.first().copied())
}

pub(super) fn select_target_window() -> Option<WindowId> {
    select_target_window_with_behavior(FileOpenBehavior::LastFocused)
}

pub(super) fn select_target_window_with_behavior(behavior: FileOpenBehavior) -> Option<WindowId> {
    let visible: Vec<_> = crate::window::main::list_visible_main_windows()
        .into_iter()
        .map(|ctx| ctx.window.id())
        .collect();
    choose_open_target(
        behavior,
        &visible,
        crate::window::main::get_last_focused_window(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_new_window_does_not_reuse_an_existing_reader() {
        assert_eq!(
            choose_open_target(FileOpenBehavior::NewWindow, &[1, 2], Some(2)),
            None
        );
    }

    #[test]
    fn default_and_legacy_requests_prefer_the_last_visible_reader() {
        for behavior in [
            FileOpenBehavior::LastFocused,
            FileOpenBehavior::CurrentScreen,
        ] {
            assert_eq!(choose_open_target(behavior, &[1, 2], Some(2)), Some(2));
            assert_eq!(choose_open_target(behavior, &[1, 2], Some(3)), Some(1));
            assert_eq!(choose_open_target(behavior, &[], Some(3)), None);
        }
    }
}
