use dioxus::prelude::*;
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IconName {
    Add,
    AlertCircle,
    AlertTriangle,
    AppWindow,
    Book,
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronUp,
    Close,
    Code,
    Command,
    Copy,
    CopyPlus,
    Download,
    Edit,
    Eye,
    EyeOff,
    File,
    FileSearch,
    FileUpload,
    Bookmark,
    Folder,
    FolderOpen,
    FolderPlus,
    FolderUp,
    Gear,
    Highlight,
    History,
    InfoCircle,
    LetterT,
    Link,
    Markdown,
    Moon,
    Maximize,
    Menu2,
    Minus,
    Photo,
    Pin,
    Power,
    Printer,
    Refresh,
    Search,
    SelectAll,
    Sidebar,
    Square,
    Squares,
    Star,
    StarFilled,
    Sun,
    SunMoon,
    Table,
    Trash,
    ZoomIn,
    ZoomOut,
    ZoomReset,
}

impl fmt::Display for IconName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            IconName::Add => "plus",
            IconName::AlertCircle => "alert-circle",
            IconName::AlertTriangle => "alert-triangle",
            IconName::AppWindow => "app-window",
            IconName::Book => "book",
            IconName::Check => "check",
            IconName::ChevronDown => "chevron-down",
            IconName::ChevronLeft => "chevron-left",
            IconName::ChevronRight => "chevron-right",
            IconName::ChevronUp => "chevron-up",
            IconName::Close => "x",
            IconName::Code => "code",
            IconName::Command => "command",
            IconName::Copy => "copy",
            IconName::CopyPlus => "copy-plus",
            IconName::Download => "download",
            IconName::Edit => "edit",
            IconName::Eye => "eye",
            IconName::EyeOff => "eye-off",
            IconName::File => "file-text",
            IconName::FileSearch => "file-search",
            IconName::FileUpload => "file-upload",
            IconName::Bookmark => "bookmark",
            IconName::Folder => "folder",
            IconName::FolderOpen => "folder-open",
            IconName::FolderPlus => "folder-plus",
            IconName::FolderUp => "folder-up",
            IconName::Gear => "settings",
            IconName::Highlight => "highlight",
            IconName::History => "history",
            IconName::InfoCircle => "info-circle",
            IconName::LetterT => "letter-t",
            IconName::Link => "link",
            IconName::Markdown => "markdown",
            IconName::Moon => "moon",
            IconName::Maximize => "maximize",
            IconName::Menu2 => "menu-2",
            IconName::Minus => "minus",
            IconName::Photo => "photo",
            IconName::Pin => "pin",
            IconName::Power => "power",
            IconName::Printer => "printer",
            IconName::Refresh => "refresh",
            IconName::Search => "search",
            IconName::SelectAll => "select-all",
            IconName::Sidebar => "layout-sidebar",
            IconName::Square => "square",
            IconName::Squares => "squares",
            IconName::Star => "star",
            IconName::StarFilled => "star-filled",
            IconName::Sun => "sun",
            IconName::SunMoon => "sun-moon",
            IconName::Table => "table",
            IconName::Trash => "trash",
            IconName::ZoomIn => "zoom-in",
            IconName::ZoomOut => "zoom-out",
            IconName::ZoomReset => "zoom-reset",
        };
        write!(f, "{}", name)
    }
}

/// One glyph from the sprite.
///
/// Original glyph size; the shared CSS scale enlarges it with its hit area.
/// Application artwork and document diagrams do not use this interface scale.
#[component]
pub fn Icon(
    name: IconName,
    #[props(default = 20)] size: u32,
    #[props(default = "")] class: &'static str,
) -> Element {
    let icon_id = format!("tabler-{}", name);

    rsx! {
        svg {
            class: "icon {class}",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            preserve_aspect_ratio: "xMidYMid meet",
            style: "--icon-base-size: {size}px;",
            "aria-hidden": "true",
            // A bare fragment, because the sprite is in this very document:
            // `crate::window::index` writes it into the body. A `<use>` that
            // names another origin is refused, and unlike a stylesheet or a
            // script no header makes it allowed.
            r#use {
                href: "#{icon_id}"
            }
        }
    }
}
