; Windows file-type registration for QuietMark.
;
; `dx bundle` renders its NSIS script from a template that installs the
; binary, shortcuts and an uninstaller, and nothing else — so Windows never
; learns that QuietMark can open a document. Without the keys below QuietMark is missing
; from a Markdown file's "Open with" menu, from the "Choose another app" dialog
; and from Settings → Apps → Default apps.
;
; Wired up through `[bundle.windows.nsis] installer_hooks` in crates/quietmark/Dioxus.toml.
; The template `!include`s this file at top level, between the install and the
; uninstall section, so it may only define sections, macros and functions — never bare
; statements. The installer shows no components page, so the section names here
; are internal.
;
; Everything is written under SHCTX, the installer's shell context: HKCU for the
; default per-user install, HKLM for a per-machine one. That puts it in the same
; hive as the Add/Remove Programs entry the template writes, so the uninstall
; below stays symmetric with it.

; The custom installer template calls this prerequisite before copying app files.
!include "${__FILEDIR__}\webview2.nsh"

!define QUIETMARK_EXE "quietmark.exe"
!define QUIETMARK_MARKDOWN_PROGID "QuietMark.Markdown"
!define QUIETMARK_TEXT_PROGID "QuietMark.Text"

; A ProgID is the file type itself: the name Explorer shows in the Type column,
; the icon it draws, and the command that opens it.
!macro QuietMarkWriteProgId ProgId TypeName
    WriteRegStr SHCTX "Software\Classes\${ProgId}" "" "${TypeName}"
    WriteRegStr SHCTX "Software\Classes\${ProgId}\DefaultIcon" "" "$INSTDIR\${QUIETMARK_EXE},0"
    WriteRegStr SHCTX "Software\Classes\${ProgId}\shell\open" "FriendlyAppName" "Quiet Mark"
    WriteRegStr SHCTX "Software\Classes\${ProgId}\shell\open\command" "" '"$INSTDIR\${QUIETMARK_EXE}" "%1"'
!macroend

; Offer QuietMark for an extension without taking it over: OpenWithProgids only adds
; a candidate to the "Open with" list, leaving whatever the user already has as
; the default. SupportedTypes is the other half — it is what the "Choose another
; app" dialog reads to decide that QuietMark is worth suggesting for this extension.
!macro QuietMarkRegisterExtension Extension ProgId
    WriteRegStr SHCTX "Software\Classes\${Extension}\OpenWithProgids" "${ProgId}" ""
    WriteRegStr SHCTX "Software\Classes\Applications\${QUIETMARK_EXE}\SupportedTypes" "${Extension}" ""
!macroend

!macro QuietMarkUnregisterExtension Extension ProgId
    DeleteRegValue SHCTX "Software\Classes\${Extension}\OpenWithProgids" "${ProgId}"
!macroend

Section "QuietMark file associations"
    !insertmacro QuietMarkWriteProgId "${QUIETMARK_MARKDOWN_PROGID}" "Markdown Document"
    !insertmacro QuietMarkWriteProgId "${QUIETMARK_TEXT_PROGID}" "Text Document"

    ; The per-executable entry is what makes the "Open with" dialog list QuietMark
    ; under a readable name instead of the raw file name of the binary.
    WriteRegStr SHCTX "Software\Classes\Applications\${QUIETMARK_EXE}" "FriendlyAppName" "Quiet Mark"
    WriteRegStr SHCTX "Software\Classes\Applications\${QUIETMARK_EXE}\DefaultIcon" "" "$INSTDIR\${QUIETMARK_EXE},0"
    WriteRegStr SHCTX "Software\Classes\Applications\${QUIETMARK_EXE}\shell\open\command" "" '"$INSTDIR\${QUIETMARK_EXE}" "%1"'

    !insertmacro QuietMarkRegisterExtension ".md" "${QUIETMARK_MARKDOWN_PROGID}"
    !insertmacro QuietMarkRegisterExtension ".markdown" "${QUIETMARK_MARKDOWN_PROGID}"
    !insertmacro QuietMarkRegisterExtension ".txt" "${QUIETMARK_TEXT_PROGID}"
    !insertmacro QuietMarkRegisterExtension ".text" "${QUIETMARK_TEXT_PROGID}"

    ; Settings → Default apps only lists an application that publishes a
    ; Capabilities key and points RegisteredApplications at it.
    WriteRegStr SHCTX "Software\QuietMark\Capabilities" "ApplicationName" "Quiet Mark"
    WriteRegStr SHCTX "Software\QuietMark\Capabilities" "ApplicationDescription" "A Markdown reader"
    WriteRegStr SHCTX "Software\QuietMark\Capabilities\FileAssociations" ".md" "${QUIETMARK_MARKDOWN_PROGID}"
    WriteRegStr SHCTX "Software\QuietMark\Capabilities\FileAssociations" ".markdown" "${QUIETMARK_MARKDOWN_PROGID}"
    WriteRegStr SHCTX "Software\QuietMark\Capabilities\FileAssociations" ".txt" "${QUIETMARK_TEXT_PROGID}"
    WriteRegStr SHCTX "Software\QuietMark\Capabilities\FileAssociations" ".text" "${QUIETMARK_TEXT_PROGID}"
    WriteRegStr SHCTX "Software\RegisteredApplications" "Quiet Mark" "Software\QuietMark\Capabilities"

    ; The shell caches the association tables; without this notification the new
    ; entries only appear after Explorer is restarted.
    System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
SectionEnd

Section "un.QuietMark file associations"
    !insertmacro QuietMarkUnregisterExtension ".md" "${QUIETMARK_MARKDOWN_PROGID}"
    !insertmacro QuietMarkUnregisterExtension ".markdown" "${QUIETMARK_MARKDOWN_PROGID}"
    !insertmacro QuietMarkUnregisterExtension ".txt" "${QUIETMARK_TEXT_PROGID}"
    !insertmacro QuietMarkUnregisterExtension ".text" "${QUIETMARK_TEXT_PROGID}"

    DeleteRegKey SHCTX "Software\Classes\${QUIETMARK_MARKDOWN_PROGID}"
    DeleteRegKey SHCTX "Software\Classes\${QUIETMARK_TEXT_PROGID}"
    DeleteRegKey SHCTX "Software\Classes\Applications\${QUIETMARK_EXE}"

    DeleteRegValue SHCTX "Software\RegisteredApplications" "Quiet Mark"
    DeleteRegKey SHCTX "Software\QuietMark"

    System::Call 'shell32.dll::SHChangeNotify(i 0x08000000, i 0, i 0, i 0)'
SectionEnd
