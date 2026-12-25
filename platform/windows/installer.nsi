; Adapted from the Dioxus CLI v0.7.10 NSIS_TEMPLATE in
; https://github.com/DioxusLabs/dioxus/blob/v0.7.10/packages/cli/src/bundler/windows.rs
; Dioxus contributors, MIT licensed. See DIOXUS-TEMPLATE-LICENSE.txt.
; Quiet Mark changes: perform the WebView2 prerequisite before all app writes;
; uninstall only the files setup installed; update an installed copy in place.

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"

; Where Windows keeps what it knows about the installed copy. Setup writes it
; under SHCTX, which without `SetShellVarContext all` is the current user.
!define QUIETMARK_UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\{{bundle_id}}"

; Basic installer attributes
Name "{{product_name}}"
OutFile "{{output_path}}"
Unicode true
{{#if install_mode_per_machine}}
InstallDir "$PROGRAMFILES\{{product_name}}"
{{else}}
InstallDir "$LOCALAPPDATA\Programs\{{product_name}}"
{{/if}}
; An update goes where the copy already is. The folder above is for a first
; install; `/D=` on the command line outranks both.
InstallDirRegKey HKCU "${QUIETMARK_UNINSTALL_KEY}" "InstallLocation"

; The folder of the copy installed now, or empty; and what the folder page says.
Var QuietMarkInstalledIn
Var QuietMarkFolderText

; Request appropriate privileges
{{#if install_mode_per_machine}}
RequestExecutionLevel admin
{{else if install_mode_both}}
RequestExecutionLevel admin
{{else}}
RequestExecutionLevel user
{{/if}}

; Version information
VIProductVersion "{{version}}.0"
VIAddVersionKey "ProductName" "{{product_name}}"
VIAddVersionKey "FileVersion" "{{version}}"
VIAddVersionKey "ProductVersion" "{{version}}"
VIAddVersionKey "FileDescription" "{{short_description}}"
{{#if publisher}}
VIAddVersionKey "CompanyName" "{{publisher}}"
{{/if}}
{{#if copyright}}
VIAddVersionKey "LegalCopyright" "{{copyright}}"
{{/if}}

; MUI settings
!define MUI_ABORTWARNING
{{#if installer_icon}}
!define MUI_ICON "{{installer_icon}}"
{{/if}}
{{#if header_image}}
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "{{header_image}}"
{{/if}}
{{#if sidebar_image}}
!define MUI_WELCOMEFINISHPAGE_BITMAP "{{sidebar_image}}"
{{/if}}

; Pages
{{#if license}}
!insertmacro MUI_PAGE_LICENSE "{{license}}"
{{/if}}
!define MUI_DIRECTORYPAGE_TEXT_TOP "$QuietMarkFolderText"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Language
!insertmacro MUI_LANGUAGE "English"
{{#each additional_languages}}
!insertmacro MUI_LANGUAGE "{{this}}"
{{/each}}

Function .onInit
    StrCpy $QuietMarkFolderText "Setup will install {{product_name}} in the folder below. To install in a different folder, click Browse. Click Install to start."
    ReadRegStr $QuietMarkInstalledIn SHCTX "${QUIETMARK_UNINSTALL_KEY}" "InstallLocation"
    ${If} $QuietMarkInstalledIn != ""
    ${AndIf} ${FileExists} "$QuietMarkInstalledIn\{{main_binary_name}}"
        StrCpy $QuietMarkFolderText "{{product_name}} is already installed on this computer. Setup will update it in the folder below, and your settings and history stay as they are. Click Install to start."
    ${Else}
        StrCpy $QuietMarkInstalledIn ""
    ${EndIf}
FunctionEnd

; Windows does not let a running program be replaced. Wait for the one in
; `Folder` to be closed, or stop before anything has been changed.
!macro QuietMarkWaitUntilClosed Folder
    ${If} ${FileExists} "${Folder}\{{main_binary_name}}"
        ${Do}
            ClearErrors
            FileOpen $0 "${Folder}\{{main_binary_name}}" a
            ${IfNot} ${Errors}
                FileClose $0
                ${ExitDo}
            ${EndIf}
            MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "{{product_name}} is open. Close all of its windows, then click Retry." /SD IDCANCEL IDRETRY +3
            SetErrorLevel 1
            Abort "{{product_name}} was open, so it was not updated."
        ${Loop}
    ${EndIf}
!macroend

; Remove the files setup put in `Folder`, by name. The folder is one the user
; chose and may hold files of their own, so it is never removed with what is in
; it: RMDir without /r takes a folder only when it is empty.
!macro QuietMarkRemoveFiles Folder
    Delete "${Folder}\{{main_binary_name}}"
    {{#each staged_files}}
    ${GetFileName} "{{this.source}}" $0
    Delete "${Folder}{{#if this.target_dir}}\{{this.target_dir}}{{/if}}\$0"
    {{#if this.target_dir}}
    RMDir "${Folder}\{{this.target_dir}}"
    {{/if}}
    {{/each}}
    Delete "${Folder}\uninstall.exe"
    RMDir "${Folder}"
!macroend

; Installer section
Section "Install"
    !insertmacro QuietMarkWaitUntilClosed "$INSTDIR"
    ${If} $QuietMarkInstalledIn != ""
        !insertmacro QuietMarkWaitUntilClosed "$QuietMarkInstalledIn"
    ${EndIf}
    ; Do not register or copy Quiet Mark until its required runtime is ready.
    Call QuietMarkEnsureWebView2

    ; Another folder was chosen this time: the copy moves there, rather than
    ; leaving one behind that nothing can uninstall. Before the new files are
    ; written, in case both names lead to the same folder.
    ${If} $QuietMarkInstalledIn != ""
    ${AndIf} $QuietMarkInstalledIn != $INSTDIR
        !insertmacro QuietMarkRemoveFiles "$QuietMarkInstalledIn"
    ${EndIf}
    SetOutPath $INSTDIR

    ; Install main binary
    File "{{main_binary_path}}"

    ; Install resources
    {{#each staged_files}}
    SetOutPath "$INSTDIR{{#if this.target_dir}}\{{this.target_dir}}{{/if}}"
    File "{{this.source}}"
    {{/each}}

    SetOutPath $INSTDIR

    ; Create uninstaller
    WriteUninstaller "$INSTDIR\uninstall.exe"

    ; Create Start Menu shortcuts
    CreateDirectory "$SMPROGRAMS\{{start_menu_folder}}"
    CreateShortcut "$SMPROGRAMS\{{start_menu_folder}}\{{product_name}}.lnk" "$INSTDIR\{{main_binary_name}}"
    CreateShortcut "$SMPROGRAMS\{{start_menu_folder}}\Uninstall {{product_name}}.lnk" "$INSTDIR\uninstall.exe"

    ; Create Desktop shortcut
    CreateShortcut "$DESKTOP\{{product_name}}.lnk" "$INSTDIR\{{main_binary_name}}"

    ; Write registry keys for Add/Remove Programs
    WriteRegStr SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "DisplayName" "{{product_name}}"
    WriteRegStr SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "DisplayVersion" "{{version}}"
    {{#if publisher}}
    WriteRegStr SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "Publisher" "{{publisher}}"
    {{/if}}
    WriteRegStr SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "InstallLocation" "$INSTDIR"

    ; Get installed size
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    IntFmt $0 "0x%08X" $0
    WriteRegDWORD SHCTX "${QUIETMARK_UNINSTALL_KEY}" \
        "EstimatedSize" "$0"
SectionEnd

{{#if installer_hooks}}
!include "{{installer_hooks}}"
{{/if}}

; Uninstaller section
Section "Uninstall"
    !insertmacro QuietMarkRemoveFiles "$INSTDIR"

    ; Remove Start Menu items
    Delete "$SMPROGRAMS\{{start_menu_folder}}\{{product_name}}.lnk"
    Delete "$SMPROGRAMS\{{start_menu_folder}}\Uninstall {{product_name}}.lnk"
    RMDir "$SMPROGRAMS\{{start_menu_folder}}"

    ; Remove Desktop shortcut
    Delete "$DESKTOP\{{product_name}}.lnk"

    ; Remove registry keys
    DeleteRegKey SHCTX "${QUIETMARK_UNINSTALL_KEY}"
SectionEnd
