; FluxCopy installer hooks (Tauri NSIS bundler). Per-user install, so all
; registry entries go under HKCU and need no administrator rights.

; Explorer right-click menu:
;   folder, folder background, drive -> "Paste with FluxCopy" (copies the files
;                                       on the clipboard into that folder)
;   file, folder                     -> "Copy with FluxCopy..." (asks for a destination)
!macro FLUX_VERB KEY NAME LABEL ARGS
  WriteRegStr HKCU "Software\Classes\${KEY}\shell\${NAME}" "MUIVerb" "${LABEL}"
  WriteRegStr HKCU "Software\Classes\${KEY}\shell\${NAME}" "Icon" "$INSTDIR\fluxcopy-gui.exe,0"
  WriteRegStr HKCU "Software\Classes\${KEY}\shell\${NAME}" "MultiSelectModel" "Player"
  WriteRegStr HKCU "Software\Classes\${KEY}\shell\${NAME}\command" "" '"$INSTDIR\fluxcopy-gui.exe" ${ARGS}'
!macroend

!macro FLUX_UNVERB KEY NAME
  DeleteRegKey HKCU "Software\Classes\${KEY}\shell\${NAME}"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Remember the language picked in the installer ($LANGUAGE: 1042 Korean,
  ; 1033 English) so the app starts in it.
  FileOpen $0 "$INSTDIR\language.ini" w
  FileWrite $0 "$LANGUAGE"
  FileClose $0

  ${If} $LANGUAGE == 1042
    StrCpy $1 "FluxCopy로 붙여넣기"
    StrCpy $2 "FluxCopy로 복사…"
  ${Else}
    StrCpy $1 "Paste with FluxCopy"
    StrCpy $2 "Copy with FluxCopy…"
  ${EndIf}
  !insertmacro FLUX_VERB "Directory" "FluxCopyPaste" "$1" '--paste "%1"'
  !insertmacro FLUX_VERB "Directory\Background" "FluxCopyPaste" "$1" '--paste "%V"'
  !insertmacro FLUX_VERB "Drive" "FluxCopyPaste" "$1" '--paste "%1"'
  !insertmacro FLUX_VERB "*" "FluxCopyTo" "$2" '--copy-to "%1"'
  !insertmacro FLUX_VERB "Directory" "FluxCopyTo" "$2" '--copy-to "%1"'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  Delete "$INSTDIR\language.ini"
  !insertmacro FLUX_UNVERB "Directory" "FluxCopyPaste"
  !insertmacro FLUX_UNVERB "Directory\Background" "FluxCopyPaste"
  !insertmacro FLUX_UNVERB "Drive" "FluxCopyPaste"
  !insertmacro FLUX_UNVERB "*" "FluxCopyTo"
  !insertmacro FLUX_UNVERB "Directory" "FluxCopyTo"
!macroend
