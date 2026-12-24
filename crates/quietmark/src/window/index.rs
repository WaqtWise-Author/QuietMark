use crate::assets::icon_sprite;
use crate::text::t;
use crate::theme::{interface_theme, resolve_color_theme, Theme};

pub fn build_custom_index(theme: Theme) -> String {
    let interface = interface_theme(theme).as_str();
    let page = resolve_color_theme(theme).as_str();
    let scale = crate::config::CONFIG.read().theme.icon_scale();
    let sprite = icon_sprite();
    let lang = "en";
    indoc::formatdoc! {r#"
    <!DOCTYPE html>
    <html lang="{lang}" data-theme="{interface}" data-page-theme="{page}" style="--icon-scale: {scale}">
        <head>
            <meta charset="utf-8">
            <title>Quiet Mark</title>
            <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
            <!-- CUSTOM HEAD -->
        </head>
        <body>
            {sprite}
            <div id="main"></div>
            <!-- MODULE LOADER -->
        </body>
    </html>
    "#}
}

fn build_viewer_window_index(title: &str, body_class: &str, theme: Theme) -> String {
    let interface = interface_theme(theme).as_str();
    let page = resolve_color_theme(theme).as_str();
    let scale = crate::config::CONFIG.read().theme.icon_scale();
    let sprite = icon_sprite();
    let lang = "en";
    indoc::formatdoc! {r#"
    <!DOCTYPE html>
    <html lang="{lang}" data-theme="{interface}" data-page-theme="{page}" style="--icon-scale: {scale}">
        <head>
            <meta charset="utf-8">
            <title>{title} - Quiet Mark</title>
            <meta name="viewport" content="width=device-width, initial-scale=1.0">
            <!-- CUSTOM HEAD -->
        </head>
        <body class="{body_class}">
            {sprite}
            <div id="main"></div>
            <!-- MODULE LOADER -->
        </body>
    </html>
    "#}
}

pub(crate) fn build_mermaid_window_index(theme: Theme) -> String {
    build_viewer_window_index(
        &t!("app.viewer_window.mermaid"),
        "viewer-window-body",
        theme,
    )
}

pub(crate) fn build_math_window_index(theme: Theme) -> String {
    build_viewer_window_index(&t!("app.viewer_window.math"), "viewer-window-body", theme)
}

pub(crate) fn build_image_window_index(theme: Theme) -> String {
    build_viewer_window_index(&t!("app.viewer_window.image"), "viewer-window-body", theme)
}

pub(crate) fn build_preferences_window_index(theme: Theme) -> String {
    build_viewer_window_index(
        &t!("app.viewer_window.preferences"),
        "preferences-window-body",
        theme,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The icons are `<use href="#tabler-…">`, which resolves in the document
    /// it is written in and nowhere else, so every window has to carry the
    /// sprite. Without it the interface renders with every icon blank and
    /// nothing reported anywhere.
    #[test]
    fn every_window_carries_the_icon_sprite() {
        for index in [
            build_custom_index(Theme::Light),
            build_mermaid_window_index(Theme::Light),
            build_math_window_index(Theme::Light),
            build_image_window_index(Theme::Light),
            build_preferences_window_index(Theme::Light),
        ] {
            assert!(
                index.contains("id=\"tabler-"),
                "sprite missing: {index:.200}"
            );
        }
    }

    /// Every window exposes English to assistive technology.
    #[test]
    fn every_window_states_the_interface_language() {
        let lang = r#"<html lang="en""#;
        for index in [
            build_custom_index(Theme::Light),
            build_mermaid_window_index(Theme::Light),
            build_math_window_index(Theme::Light),
            build_image_window_index(Theme::Light),
            build_preferences_window_index(Theme::Light),
        ] {
            assert!(index.contains(lang), "no {lang}: {index:.200}");
        }
    }

    /// The protocol serves the page as `text/html` with no charset, so
    /// without a declaration a legacy encoding could corrupt symbols and paths.
    /// The declaration counts only within the first 1024 bytes.
    #[test]
    fn every_window_declares_utf8_before_any_text() {
        let charset = r#"<meta charset="utf-8">"#;
        for index in [
            build_custom_index(Theme::Light),
            build_mermaid_window_index(Theme::Light),
            build_math_window_index(Theme::Light),
            build_image_window_index(Theme::Light),
            build_preferences_window_index(Theme::Light),
        ] {
            let at = index.find(charset);
            assert!(
                at.is_some_and(|at| at < 1024 && at < index.find("<title>").unwrap()),
                "no leading {charset}: {index:.200}"
            );
        }
    }
}
