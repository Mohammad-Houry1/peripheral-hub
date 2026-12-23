; Already installed: update in place without asking, then reopen the app.
; Tauri has no hook that runs before its "already installed" page, so this borrows
; the finish page hook, which is expanded early enough to register a GUI init function.
!macro NSIS_HOOK_PREFINISHPAGE
  Var Updating
  !define MUI_CUSTOMFUNCTION_GUIINIT UpdateIfInstalled
  Function UpdateIfInstalled
    Push $0
    ReadRegStr $0 SHCTX "${UNINSTKEY}" "UninstallString"
    ${If} $0 != ""
      StrCpy $Updating 1
      StrCpy $PassiveMode 1
      StrCpy $UpdateMode 1
    ${EndIf}
    Pop $0
  FunctionEnd
!macroend

; The fan helper runs as administrator, so the installer can't close it and would give up. It ends
; by itself as soon as the app does.
!macro NSIS_HOOK_PREINSTALL
  ${If} $Updating = 1
    nsis_tauri_utils::KillProcessCurrentUser "${MAINBINARYNAME}.exe"
    Pop $0
    Sleep 1500
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $Updating = 1
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
!macroend
