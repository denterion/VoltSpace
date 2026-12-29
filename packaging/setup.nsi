Unicode true
RequestExecutionLevel user
SetCompressor /SOLID zlib
ManifestDPIAware true
!include "MUI2.nsh"
!include "nsDialogs.nsh"
!include "x64.nsh"
Name "VoltSpace ${VERSION}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\VoltSpace-${VERSION}"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoltSpace-${VERSION}"
!define MUI_ICON "${ART}\voltspace.ico"
!define MUI_UNICON "${ART}\voltspace.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "${ART}\finish.bmp"
!define MUI_FINISHPAGE_RUN "$INSTDIR\VoltSpace.exe"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\manual\index.html"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(Handbook)"
!define MUI_FINISHPAGE_TEXT "$(Ready)"
BrandingText "VoltSpace   /   GPL-3.0   /   x64"
Var PathBox
Var ShortcutBox
Var DesktopChoice
Page custom Options CheckFolder
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

LangString Title ${LANG_RUSSIAN} "Установка VoltSpace"
LangString Title ${LANG_ENGLISH} "Install VoltSpace"
LangString Subtitle ${LANG_RUSSIAN} "Для текущего пользователя   ·   Windows x64"
LangString Subtitle ${LANG_ENGLISH} "Current user   ·   Windows x64"
LangString Intro ${LANG_RUSSIAN} "Схемы 2D и 3D, 65 элементов, 8 примеров и руководство. Интернет не нужен."
LangString Intro ${LANG_ENGLISH} "2D and 3D circuits, 65 components, 8 examples and an offline handbook. No downloads."
LangString Location ${LANG_RUSSIAN} "Папка установки    ·    до ${SIZEMB} МБ на диске"
LangString Location ${LANG_ENGLISH} "Installation folder    ·    up to ${SIZEMB} MB on disk"
LangString Browse ${LANG_RUSSIAN} "Обзор…"
LangString Browse ${LANG_ENGLISH} "Browse…"
LangString Shortcut ${LANG_RUSSIAN} "Создать ярлык на рабочем столе"
LangString Shortcut ${LANG_ENGLISH} "Create a desktop shortcut"
LangString Terms ${LANG_RUSSIAN} "Лицензия GPL-3.0"
LangString Terms ${LANG_ENGLISH} "GPL-3.0 license"
LangString Empty ${LANG_RUSSIAN} "Выберите новую пустую папку с правом записи. Существующие файлы сохранены."
LangString Empty ${LANG_ENGLISH} "Choose a new, empty, writable directory. Existing files were kept."
LangString Ready ${LANG_RUSSIAN} "Приложение установлено. Начните с интерактивного опыта на стартовом экране. Повторить его можно через меню «Справка»."
LangString Ready ${LANG_ENGLISH} "VoltSpace is ready. Try the interactive experiment on the start screen. Replay it from the Help menu."
LangString Handbook ${LANG_RUSSIAN} "Открыть руководство на английском"
LangString Handbook ${LANG_ENGLISH} "Open the offline handbook"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "VoltSpace requires Windows x64." /SD IDOK
    Abort
  ${EndIf}
  StrCpy $DesktopChoice ${BST_CHECKED}
  ${IfNot} ${Silent}
    !insertmacro MUI_LANGDLL_DISPLAY
  ${EndIf}
FunctionEnd

Function Options
  !insertmacro MUI_HEADER_TEXT "$(Title)" "$(Subtitle)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 100% 24u "   VoltSpace    /    ${VERSION}"
  Pop $0
  CreateFont $1 "Segoe UI" 13 600
  SendMessage $0 ${WM_SETFONT} $1 1
  SetCtlColors $0 43E5BF 192027
  ${NSD_CreateLabel} 0 31u 100% 23u "$(Intro)"
  Pop $0
  ${NSD_CreateLabel} 0 59u 100% 12u "$(Location)"
  Pop $0
  ${NSD_CreateDirRequest} 0 74u 78% 14u "$INSTDIR"
  Pop $PathBox
  ${NSD_CreateButton} 80% 73u 20% 16u "$(Browse)"
  Pop $0
  ${NSD_OnClick} $0 ChooseFolder
  ${NSD_CreateCheckbox} 0 99u 100% 13u "$(Shortcut)"
  Pop $ShortcutBox
  ${NSD_SetState} $ShortcutBox $DesktopChoice
  ${NSD_CreateLink} 0 122u 100% 14u "$(Terms)"
  Pop $0
  ${NSD_OnClick} $0 ShowLicense
  nsDialogs::Show
FunctionEnd

Function ShowLicense
  Pop $0
  InitPluginsDir
  File "/oname=$PLUGINSDIR\VoltSpace-GPL.txt" "${ROOT}\LICENSE"
  ExecShell "open" "$PLUGINSDIR\VoltSpace-GPL.txt"
FunctionEnd

Function ChooseFolder
  Pop $0
  ${NSD_GetText} $PathBox $1
  nsDialogs::SelectFolderDialog "$(Location)" "$1"
  Pop $0
  ${If} $0 != error
    ${NSD_SetText} $PathBox "$0\VoltSpace-${VERSION}"
  ${EndIf}
FunctionEnd

Function CheckFolder
  ${NSD_GetText} $PathBox $INSTDIR
  ${NSD_GetState} $ShortcutBox $DesktopChoice
  Call ValidateDestination
FunctionEnd

Function ValidateDestination
  StrCmp $INSTDIR "" invalid
  GetFullPathName $0 "$INSTDIR"
  StrCmp $0 "" invalid
  StrCpy $INSTDIR "$0"
  FindFirst $0 $1 "$INSTDIR\*"
  loop:
  StrCmp $1 "" empty
  StrCmp $1 "." next
  StrCmp $1 ".." next
  FindClose $0
  Goto invalid
  next:
  FindNext $0 $1
  Goto loop
  empty:
  FindClose $0
  ClearErrors
  CreateDirectory "$INSTDIR"
  IfErrors invalid
  Return
  invalid:
  MessageBox MB_ICONSTOP "$(Empty)" /SD IDOK
  SetErrorLevel 2
  Abort
FunctionEnd

Section
  Call ValidateDestination
  SetOutPath "$INSTDIR"
  File /r "${ROOT}\*"
  ${If} $LANGUAGE == ${LANG_ENGLISH}
    FileOpen $0 "$INSTDIR\voltspace-settings.json" w
    FileWrite $0 '{"english":true,"view_3d":false,"hide_grid":false}'
    FileClose $0
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\VoltSpace ${VERSION}.lnk" "$INSTDIR\VoltSpace.exe" "" "$INSTDIR\Uninstall.exe"
  ${If} $DesktopChoice == ${BST_CHECKED}
    CreateShortcut "$DESKTOP\VoltSpace ${VERSION}.lnk" "$INSTDIR\VoltSpace.exe" "" "$INSTDIR\Uninstall.exe"
    WriteRegDWORD HKCU "${KEY}" "DesktopLink" 1
  ${EndIf}
  WriteRegStr HKCU "${KEY}" "DisplayName" "VoltSpace ${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" ${SIZEKB}
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  SetErrorLevel 0
SectionEnd

Section "Uninstall"
  !include "${REMOVE}"
  ReadRegStr $0 HKCU "${KEY}" "InstallLocation"
  ${If} $0 == $INSTDIR
    ReadRegDWORD $0 HKCU "${KEY}" "DesktopLink"
    ${If} $0 == 1
      Delete "$DESKTOP\VoltSpace ${VERSION}.lnk"
    ${EndIf}
    Delete "$SMPROGRAMS\VoltSpace ${VERSION}.lnk"
    DeleteRegKey HKCU "${KEY}"
  ${EndIf}
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
