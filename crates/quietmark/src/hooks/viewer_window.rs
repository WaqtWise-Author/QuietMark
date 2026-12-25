/// Common hooks for specialized viewer windows (Mermaid, Math, Image).
/// Provides reusable functionality for window lifecycle and zoom synchronization.
use dioxus::desktop::window;
use dioxus::prelude::*;

use crate::assets::main_script_url;
use crate::components::icon::{Icon, IconName};

/// Synchronize zoom level between JavaScript and Rust.
/// Establishes a bidirectional channel for zoom updates.
/// The JavaScript side should call `window.updateZoomLevel(zoomPercent)`.
pub fn use_zoom_sync(mut zoom_level: Signal<i32>) {
    use_effect(move || {
        spawn(async move {
            let mut eval_provider = dioxus::document::eval(indoc::indoc! {r#"
                window.updateZoomLevel = (zoom) => {
                    dioxus.send({ zoom: Math.round(zoom) });
                };
            "#});

            while let Ok(data) = eval_provider.recv::<serde_json::Value>().await {
                if let Some(zoom) = data.get("zoom").and_then(|v| v.as_i64()) {
                    zoom_level.set(zoom as i32);
                }
            }
        });
    });
}

/// Setup clipboard handler for viewer windows.
/// Registers `window.rustCopyImage(dataUrl)` to bridge JS clipboard requests to Rust.
pub fn use_clipboard_image_handler() {
    use_effect(move || {
        spawn(async move {
            let mut eval = dioxus::document::eval(indoc::indoc! {r#"
                window.rustCopyImage = (dataUrl) => {
                    dioxus.send({ type: "image", data: dataUrl });
                };
            "#});

            while let Ok(msg) = eval.recv::<serde_json::Value>().await {
                if let Some(data_url) = msg.get("data").and_then(|v| v.as_str()) {
                    let data_url = data_url.to_string();
                    std::thread::spawn(move || {
                        crate::utils::clipboard::copy_image_from_data_url(&data_url);
                    });
                }
            }
        });
    });
}

/// Copy status for visual feedback on copy buttons.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum CopyStatus {
    #[default]
    Idle,
    Copying,
    Success,
    Error,
}

/// Reusable copy image button that calls a JS function and shows feedback.
///
/// `js_function` names the frontend export to call (e.g.
/// "copyImageToClipboard", "copyMathAsImage"); `label` is the aria label.
#[component]
pub fn CopyImageButton(js_function: String, label: String) -> Element {
    let mut copy_status = use_signal(|| CopyStatus::Idle);

    let handle_click = move |_| {
        let js_function = js_function.clone();
        let main_script = main_script_url();
        spawn(async move {
            copy_status.set(CopyStatus::Copying);

            let mut eval = document::eval(&indoc::formatdoc! {r#"
                (async () => {{
                    const {{ {js_function} }} = await import("{main_script}");
                    try {{
                        await {js_function}();
                        dioxus.send(true);
                    }} catch (error) {{
                        console.error("Failed to copy:", error);
                        dioxus.send(false);
                    }}
                }})();
            "#});

            let result =
                tokio::time::timeout(std::time::Duration::from_secs(5), eval.recv::<bool>()).await;

            match result {
                Ok(Ok(true)) => {
                    copy_status.set(CopyStatus::Success);
                }
                _ => {
                    tracing::error!("Failed to copy as image");
                    copy_status.set(CopyStatus::Error);
                }
            }

            // Reset after 2 seconds
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            copy_status.set(CopyStatus::Idle);
        });
    };

    let (icon, extra_class) = match *copy_status.read() {
        CopyStatus::Idle => (IconName::Photo, ""),
        CopyStatus::Copying => (IconName::Photo, "copying"),
        CopyStatus::Success => (IconName::Check, "copied"),
        CopyStatus::Error => (IconName::Close, "error"),
    };

    let is_copying = matches!(*copy_status.read(), CopyStatus::Copying);

    rsx! {
        button {
            class: "viewer-control-btn {extra_class}",
            "aria-label": "{label}",
            title: "{label}",
            disabled: is_copying,
            onclick: handle_click,
            Icon { name: icon, size: 18 }
        }
    }
}

/// Dispatch a theme-changed event to JavaScript.
/// Call from a `use_effect` that watches the current_theme signal.
pub fn use_native_chrome(current_theme: Signal<crate::theme::Theme>) {
    use_effect(move || {
        window()
            .window
            .set_theme(Some(crate::window::native_theme(current_theme())));
    });
    use_effect(move || {
        spawn(async move {
            let _ = document::eval(include_str!("chrome_tooltip.js")).await;
        });
    });
}

pub fn use_theme_dispatch(current_theme: Signal<crate::theme::Theme>) {
    use_native_chrome(current_theme);
    // The renderer is told which reading theme to paint, not which mode, so
    // the configured choice for each mode resolves here.
    let color_theme = crate::theme::use_color_theme(current_theme);
    use_effect(move || {
        let script = crate::theme::theme_update_script(
            crate::theme::interface_theme(current_theme()),
            color_theme(),
        );

        spawn(async move {
            if let Err(e) = document::eval(&script).await {
                tracing::debug!("Failed to dispatch theme change event: {}", e);
            }
        });
    });
}

/// Load the frontend's entry for a viewer window and hand it what to show.
///
/// `kind` names the window in the logs; `args` are JavaScript expressions,
/// JSON as a rule.
pub fn spawn_viewer_init(kind: &'static str, function: &'static str, args: Vec<String>) {
    let script = viewer_init_script(&main_script_url(), kind, function, &args);
    spawn(async move {
        if let Err(e) = document::eval(&script).await {
            tracing::error!("Failed to initialize {kind} window: {e}");
        }
    });
}

fn viewer_init_script(main_script: &str, kind: &str, function: &str, args: &[String]) -> String {
    let args = args.join(", ");
    indoc::formatdoc! {r#"
        (async () => {{
            try {{
                const {{ {function} }} = await import("{main_script}");
                await {function}({args});
            }} catch (error) {{
                console.error("Failed to load {kind} window module:", error);
            }}
        }})();
    "#}
}

#[cfg(test)]
mod tests {
    use super::viewer_init_script;

    #[test]
    fn the_init_script_imports_the_window_s_entry_and_calls_it_with_its_arguments() {
        let script = viewer_init_script(
            "/main.js",
            "math",
            "initMathWindow",
            &[r#""E = mc^2""#.to_string(), r#""dark""#.to_string()],
        );
        assert_eq!(
            script,
            indoc::indoc! {r#"
                (async () => {
                    try {
                        const { initMathWindow } = await import("/main.js");
                        await initMathWindow("E = mc^2", "dark");
                    } catch (error) {
                        console.error("Failed to load math window module:", error);
                    }
                })();
            "#}
        );
    }
}
