//! Exercise the desktop's actual label functions on a host without WebView2.
//! Rust syntax parsing selects existing functions/tests; no implementation is
//! duplicated here. Future Action variants must be handled by the same match.
use quote::ToTokens;
use std::{env, fs, path::PathBuf};
use syn::Item;

fn main() {
    println!("cargo:rerun-if-env-changed=QUIETMARK_DESKTOP_TEST_ROOT");
    let root = env::var_os("QUIETMARK_DESKTOP_TEST_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/quietmark/src")
        });
    let root = root
        .canonicalize()
        .expect("desktop source directory exists");
    let path = root.join("keybindings.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    println!("cargo:rerun-if-changed={}", root.display());
    println!(
        "cargo:rustc-env=QUIETMARK_DESKTOP_TEST_ROOT={}",
        root.display()
    );
    let source = fs::read_to_string(path).expect("read desktop keybindings");
    let parsed = syn::parse_file(&source).expect("parse desktop keybindings");
    let names = [
        "action_name",
        "command_name",
        "action_title",
        "action_group_name",
        "context_name",
    ];
    let test_names = [
        "english_action_titles_follow_the_ui_labels",
        "an_english_command_name_is_the_library_label",
        "english_group_and_context_names_are_the_library_labels",
    ];
    let mut functions =
        String::from("use quietmark_keybindings::{Action, KeyContext};\nuse crate::text::t;\n");
    let mut tests = String::from(
        "#[cfg(test)] mod tests { use super::*; use quietmark_keybindings::ACTION_GROUPS;\n",
    );
    let mut selected = 0;
    let mut selected_tests = 0;
    for item in parsed.items {
        match item {
            Item::Fn(function) if names.iter().any(|name| function.sig.ident == name) => {
                functions.push_str(&function.into_token_stream().to_string());
                functions.push('\n');
                selected += 1;
            }
            Item::Mod(module) if module.ident == "tests" => {
                if let Some((_, items)) = module.content {
                    for item in items {
                        if let Item::Fn(function) = item {
                            if test_names.iter().any(|name| function.sig.ident == name) {
                                tests.push_str(&function.into_token_stream().to_string());
                                tests.push('\n');
                                selected_tests += 1;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    assert_eq!(
        selected,
        names.len(),
        "all production label functions must be selected"
    );
    assert_eq!(
        selected_tests,
        test_names.len(),
        "all production label tests must be selected"
    );
    tests.push_str("}\n");
    functions.push_str(&tests);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("desktop_labels.rs"),
        format_generated(&functions),
    )
    .expect("write host-test module");
    reader_contracts(&root);
    theme_contracts(&root);
    cli_contracts(&root);
    preferences_navigation(&root);
    find_component(&root);
}

// Compile and SSR-render the real Find component without loading native windows.
fn find_component(root: &std::path::Path) {
    for (input, output) in [
        ("components/find.rs", "find_component.rs"),
        ("keybindings/dispatcher/search.rs", "find_dispatcher.rs"),
    ] {
        let path = root.join(input);
        println!("cargo:rerun-if-changed={}", path.display());
        let mut source = syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap();
        // include! cannot introduce the file's module-level documentation.
        source.attrs.clear();
        fs::write(
            PathBuf::from(env::var_os("OUT_DIR").unwrap()).join(output),
            prettyplease::unparse(&source),
        )
        .unwrap();
    }
}

fn preferences_navigation(root: &std::path::Path) {
    let path = root.join("components/content/preferences_view/main_view.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let parsed = syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap();
    let mut output = String::new();
    let mut selected = 0;
    for item in parsed.items {
        let keep = match &item {
            Item::Enum(item) => item.ident == "PreferencesTab",
            Item::Impl(item) => matches!(&*item.self_ty, syn::Type::Path(path)
                if path.path.is_ident("PreferencesTab")),
            _ => false,
        };
        if keep {
            output.push_str(&item.into_token_stream().to_string());
            selected += 1;
        }
    }
    assert_eq!(selected, 2);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("preferences_navigation.rs"),
        format_generated(&output),
    )
    .unwrap();
}

fn cli_contracts(root: &std::path::Path) {
    let path = root.join("main.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let parsed = syn::parse_file(&fs::read_to_string(path).unwrap()).unwrap();
    let mut output = String::new();
    let mut selected = 0;
    for item in parsed.items {
        let keep = match &item {
            Item::Struct(item) => item.ident == "Cli",
            Item::Enum(item) => item.ident == "OpenModeArg",
            Item::Mod(item) => item.ident == "tests",
            _ => false,
        };
        if keep {
            output.push_str(&item.into_token_stream().to_string());
            selected += 1;
        }
    }
    assert_eq!(selected, 3);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("desktop_cli.rs"),
        format_generated(&output),
    )
    .unwrap();
}

fn theme_contracts(root: &std::path::Path) {
    let path = root.join("theme.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let source = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
    let mut output = String::new();
    let mut selected = 0;
    for item in source.items {
        let keep = match &item {
            Item::Enum(item) => item.ident == "ResolvedTheme",
            Item::Fn(item) => [
                "fixed_theme",
                "interface_theme",
                "resolve_theme",
                "theme_update_script",
            ]
            .iter()
            .any(|name| item.sig.ident == name),
            _ => false,
        };
        if keep {
            output.push_str(&item.into_token_stream().to_string());
            selected += 1;
        }
    }
    assert_eq!(selected, 5);
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("theme_policy.rs"),
        format_generated(&output),
    )
    .unwrap();
}

// Compile the production clipboard method and launch-option policy with their
// real unit tests. Desktop window services are deliberately outside this harness.
fn reader_contracts(root: &std::path::Path) {
    use syn::{ImplItem, Type};
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let state_path = root.join("state/app_state.rs");
    println!("cargo:rerun-if-changed={}", state_path.display());
    let source = syn::parse_file(&fs::read_to_string(&state_path).unwrap()).unwrap();
    let mut clipboard = String::new();
    for item in source.items {
        match item {
            Item::Impl(implementation) => {
                for item in implementation.items {
                    if let ImplItem::Fn(function) = item {
                        if [
                            "document_content_to_copy",
                            "close_search",
                            "open_search_with_text",
                        ]
                        .iter()
                        .any(|name| function.sig.ident == name)
                        {
                            clipboard.push_str(&format!(
                                "impl AppState {{ {} }}",
                                function.into_token_stream()
                            ));
                        }
                    }
                }
            }
            Item::Mod(module) if module.ident == "document_clipboard_tests" => {
                clipboard.push_str(&module.into_token_stream().to_string());
            }
            _ => {}
        }
    }
    assert!(clipboard.contains("document_content_to_copy"));
    fs::write(
        out.join("clipboard_contracts.rs"),
        format_generated(&clipboard),
    )
    .unwrap();

    let zoom_path = root.join("state/app_state/zoom.rs");
    println!("cargo:rerun-if-changed={}", zoom_path.display());
    let zoom = fs::read_to_string(&zoom_path).unwrap();
    let zoom = zoom
        .replace(
            "//! Current document zoom; the last one used is what the next window starts at.\n",
            "",
        )
        .replace("use crate::state::AppState;", "");
    let clipboard_path = out.join("clipboard_contracts.rs");
    let mut clipboard = fs::read_to_string(&clipboard_path).unwrap();
    clipboard.push_str(&zoom);
    fs::write(clipboard_path, format_generated(&clipboard)).unwrap();

    let path = root.join("window/main.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let source = syn::parse_file(&fs::read_to_string(&path).unwrap()).unwrap();
    let mut window = String::new();
    let tests = [
        "blank_params",
        "legacy_window_options_only_override_theme",
        "legacy_geometry_does_not_change_reader_defaults",
    ];
    let mut selected = 0;
    for item in source.items {
        match item {
            Item::Struct(item) if item.ident == "CreateMainWindowConfigParams" => {
                window.push_str(&item.into_token_stream().to_string())
            }
            Item::Impl(item) if matches!(&*item.self_ty, Type::Path(path) if path.path.is_ident("CreateMainWindowConfigParams")) => {
                for item in item.items {
                    if let ImplItem::Fn(function) = item {
                        if function.sig.ident == "with_window_options" {
                            window.push_str(&format!(
                                "impl CreateMainWindowConfigParams {{ {} }}",
                                function.into_token_stream()
                            ));
                        }
                    }
                }
            }
            Item::Mod(module) if module.ident == "tests" => {
                for item in module.content.unwrap().1 {
                    if let Item::Fn(function) = item {
                        if tests.iter().any(|name| function.sig.ident == name) {
                            window.push_str(&function.into_token_stream().to_string());
                            selected += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    assert_eq!(selected, tests.len());
    fs::write(out.join("window_policy.rs"), format_generated(&window)).unwrap();
    let path = root.join("components/content/preferences_view/tabs/reading_tab.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let reading = fs::read_to_string(&path).unwrap().replace(
        "use dioxus::desktop::tao::window::WindowId;",
        "use crate::events::WindowId;",
    );
    fs::write(out.join("reading_tab.rs"), reading).unwrap();
    let path = root.join("components/content/preferences_view/current_zoom.rs");
    println!("cargo:rerun-if-changed={}", path.display());
    let sync = fs::read_to_string(&path).unwrap().replace(
        "use dioxus::desktop::tao::window::WindowId;",
        "use crate::events::WindowId;",
    );
    fs::write(out.join("current_zoom.rs"), sync).unwrap();
}

// Keep generated adjacent `if` statements on distinct lines so Clippy sees
// the same layout as the formatted production source.
fn format_generated(source: &str) -> String {
    prettyplease::unparse(&syn::parse_file(source).expect("generated Rust parses"))
}
