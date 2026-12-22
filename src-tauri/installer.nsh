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

!macro NSIS_HOOK_POSTINSTALL
  ${If} $Updating = 1
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
!macroend
