!macro NSIS_HOOK_POSTINSTALL
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.md\shell\OpenWithTildex" "" "Open with Tildex"
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.md\shell\OpenWithTildex" "Icon" '"$INSTDIR\Tildex.exe",0'
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.md\shell\OpenWithTildex\command" "" '"$INSTDIR\Tildex.exe" "%1"'

  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.markdown\shell\OpenWithTildex" "" "Open with Tildex"
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.markdown\shell\OpenWithTildex" "Icon" '"$INSTDIR\Tildex.exe",0'
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.markdown\shell\OpenWithTildex\command" "" '"$INSTDIR\Tildex.exe" "%1"'

  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.mdown\shell\OpenWithTildex" "" "Open with Tildex"
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.mdown\shell\OpenWithTildex" "Icon" '"$INSTDIR\Tildex.exe",0'
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.mdown\shell\OpenWithTildex\command" "" '"$INSTDIR\Tildex.exe" "%1"'

  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.txt\shell\OpenWithTildex" "" "Open with Tildex"
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.txt\shell\OpenWithTildex" "Icon" '"$INSTDIR\Tildex.exe",0'
  WriteRegStr SHCTX "Software\Classes\SystemFileAssociations\.txt\shell\OpenWithTildex\command" "" '"$INSTDIR\Tildex.exe" "%1"'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DeleteRegKey SHCTX "Software\Classes\SystemFileAssociations\.md\shell\OpenWithTildex"
  DeleteRegKey SHCTX "Software\Classes\SystemFileAssociations\.markdown\shell\OpenWithTildex"
  DeleteRegKey SHCTX "Software\Classes\SystemFileAssociations\.mdown\shell\OpenWithTildex"
  DeleteRegKey SHCTX "Software\Classes\SystemFileAssociations\.txt\shell\OpenWithTildex"
!macroend
