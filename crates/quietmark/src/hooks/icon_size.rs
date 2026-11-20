//! Interface glyph scale, independent of document zoom and color palettes.
use dioxus::prelude::*;

use crate::config::{Config, CONFIG, CONFIG_CHANGED_BROADCAST};

/// Preferences preview their draft immediately. Every other window follows the
/// existing saved-config broadcast, including windows already open during an edit.
pub fn use_icon_size(draft: Option<Signal<Config>>) {
    let mut saved = use_signal(|| CONFIG.read().theme.icon_scale());
    use_future(move || async move {
        let mut receiver = CONFIG_CHANGED_BROADCAST.subscribe();
        while let Ok(()) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) =
            receiver.recv().await
        {
            saved.set(CONFIG.read().theme.icon_scale());
        }
    });
    use_effect(move || {
        let scale = match draft {
            Some(config) => config.read().theme.icon_scale(),
            None => saved(),
        };
        let script = icon_scale_script(scale);
        spawn(async move {
            if let Err(error) = document::eval(&script).await {
                tracing::debug!("Could not apply interface icon size: {error}");
            }
        });
    });
}

fn icon_scale_script(scale: f64) -> String {
    // Both callers use ThemeConfig::icon_scale, which bounds this to 1..=2.
    format!("document.documentElement.style.setProperty('--icon-scale', '{scale}');")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_script_uses_the_same_bounded_scale_as_initial_html() {
        for (scale, expected) in [(1.0, "1"), (1.5, "1.5"), (2.0, "2")] {
            assert_eq!(
                icon_scale_script(scale),
                format!(
                    "document.documentElement.style.setProperty('--icon-scale', '{expected}');"
                )
            );
        }
    }
}
