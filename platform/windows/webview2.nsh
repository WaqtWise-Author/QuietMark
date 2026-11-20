; Microsoft Evergreen WebView2 prerequisite for the Windows x64 installer.
; https://learn.microsoft.com/microsoft-edge/webview2/concepts/distribution
!include "WordFunc.nsh"
!include "LogicLib.nsh"

!define QUIETMARK_WEBVIEW2_KEY "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

Var QuietMarkWebView2Version
Var QuietMarkWebView2ExitCode
Var QuietMarkWebView2Wait

; Use explicit views (no SetRegView side effects on app/file association keys).
; A nonempty version greater than 0.0.0.0 is Microsoft's documented criterion.
!macro QuietMarkCheckWebView2 Root
    ReadRegStr $0 ${Root} "${QUIETMARK_WEBVIEW2_KEY}" "pv"
    ${If} $0 != ""
        ${VersionCompare} "$0" "0.0.0.0" $1
        ${If} $1 == "1"
            Goto webview2_found
        ${EndIf}
    ${EndIf}
!macroend

Function QuietMarkFindWebView2
    Push $0
    Push $1
    StrCpy $QuietMarkWebView2Version ""
    ; HKLM32/HKCU32 are the documented x64 Windows locations. Also check
    ; the native views for machines with atypical Edge Update registration.
    !insertmacro QuietMarkCheckWebView2 HKLM32
    !insertmacro QuietMarkCheckWebView2 HKCU32
    !insertmacro QuietMarkCheckWebView2 HKLM64
    !insertmacro QuietMarkCheckWebView2 HKCU64
    Goto webview2_find_done

webview2_found:
    StrCpy $QuietMarkWebView2Version $0
webview2_find_done:
    Pop $1
    Pop $0
    ClearErrors
FunctionEnd

; Called as the first operation in the main installer section, before app
; files, shortcuts, or uninstall registration are written.
Function QuietMarkEnsureWebView2
    Call QuietMarkFindWebView2
    StrCmp $QuietMarkWebView2Version "" webview2_install webview2_ready

webview2_install:
    DetailPrint "WebView2 Runtime not detected. Installing Microsoft Evergreen WebView2..."
    InitPluginsDir
    SetOutPath "$PLUGINSDIR"
    ClearErrors
    File /oname=MicrosoftEdgeWebview2Setup.exe "${__FILEDIR__}\.webview2\MicrosoftEdgeWebview2Setup.exe"
    IfErrors webview2_extract_failed

    ClearErrors
    ExecWait '"$PLUGINSDIR\MicrosoftEdgeWebview2Setup.exe" /silent /install' $QuietMarkWebView2ExitCode
    IfErrors 0 webview2_recheck
    StrCpy $QuietMarkWebView2ExitCode "could not start"

webview2_recheck:
    Delete "$PLUGINSDIR\MicrosoftEdgeWebview2Setup.exe"
    ; Installation (including a concurrent installer) may have succeeded
    ; even after a nonzero exit code. Conversely, zero alone proves nothing.
    StrCpy $QuietMarkWebView2Wait 20
webview2_poll:
    Call QuietMarkFindWebView2
    StrCmp $QuietMarkWebView2Version "" 0 webview2_ready
    IntOp $QuietMarkWebView2Wait $QuietMarkWebView2Wait - 1
    IntCmp $QuietMarkWebView2Wait 0 webview2_failed webview2_failed
    Sleep 500
    Goto webview2_poll

webview2_extract_failed:
    StrCpy $QuietMarkWebView2ExitCode "could not extract"
webview2_failed:
    DetailPrint "WebView2 Runtime is still unavailable (bootstrapper: $QuietMarkWebView2ExitCode)."
    MessageBox MB_OK|MB_ICONSTOP "Quiet Mark requires Microsoft Edge WebView2 Runtime, but setup could not install it.$\r$\n$\r$\nCheck your internet connection or install the Evergreen Runtime from https://developer.microsoft.com/microsoft-edge/webview2/ and run Quiet Mark setup again.$\r$\n$\r$\nBootstrapper result: $QuietMarkWebView2ExitCode" /SD IDOK
    SetErrorLevel 1
    Abort

webview2_ready:
    DetailPrint "WebView2 Runtime detected: $QuietMarkWebView2Version. Continuing Quiet Mark setup."
    ClearErrors
FunctionEnd
