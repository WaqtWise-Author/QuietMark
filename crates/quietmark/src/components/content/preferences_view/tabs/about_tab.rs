use crate::components::icon::{Icon, IconName};
use crate::config::Config;
use crate::text::t;
use crate::utils::file_operations;
use dioxus::prelude::*;

#[component]
pub fn AboutTab() -> Element {
    let icon = crate::assets::app_icon_data_url();
    let version_text = t!(
        "preferences.about.version",
        version = env!("QUIETMARK_BUILD_VERSION")
    )
    .to_string();
    let config_dir_path = Config::path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let config_dir_text = config_dir_path.display().to_string();

    rsx! {
        div {
            class: "about-page",

            div {
                class: "about-container",

                // Icon
                div {
                    class: "about-icon",
                    img {
                        src: "{icon}",
                        alt: "Quiet Mark",
                    }
                }

                // Title
                h2 { class: "about-title", "Quiet Mark" }

                // Version
                p { class: "about-version", "{version_text}" }

                p { class: "about-version", {t!("preferences.about.author").to_string()} }
                p { class: "about-version", {t!("preferences.about.publisher").to_string()} }

                // Configuration directory
                div {
                    class: "about-config-dir",
                    p { class: "about-config-dir-label", {t!("preferences.about.config_dir").to_string()} }
                    div {
                        class: "about-config-dir-row",
                        input {
                            class: "about-config-dir-input",
                            r#type: "text",
                            value: "{config_dir_text}",
                            readonly: true,
                            aria_label: t!("preferences.about.config_dir").to_string(),
                        }
                        button {
                            class: "about-config-dir-button",
                            onclick: {
                                let config_dir_path = config_dir_path.clone();
                                move |_| {
                                    file_operations::open_directory_in_finder(&config_dir_path);
                                }
                            },
                            span { class: "about-link-icon", Icon { name: IconName::FolderOpen, size: 20 } }
                            span { class: "about-link-text", {t!("preferences.about.open_in_finder").to_string()} }
                        }
                    }
                }

            }
        }
    }
}
