/// Something the app can be asked to do by name.
///
/// A shortcut names one of these, and so do the menu items, buttons and mouse
/// buttons that do the same thing a shortcut does or that are answered in the
/// same place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    ScrollDown,
    ScrollUp,
    ScrollPageDown,
    ScrollPageUp,
    ScrollTop,
    ScrollBottom,

    HistoryBack,
    HistoryForward,

    SearchOpen,
    SearchNext,
    SearchPrev,
    /// Let the search go from inside its own field.
    SearchClear,
    SearchPinCurrent,

    CopyFilePath,
    CopyDocumentContent,

    WindowDuplicate,
    WindowReload,
    WindowToggleDistractionFreeFullScreen,

    TabNext,
    TabPrevious,

    FileOpen,
    FileOpenLink,
    FileOpenLinkInNewWindow,
    FileSaveImageAs,
    FileRevealInFinder,
    FilePrint,

    /// Leave full screen, or put away whatever is open over the document.
    Cancel,
}
