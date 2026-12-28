Unicode true
RequestExecutionLevel user
SetCompressor /SOLID zlib
Name "VoltSpace ${VERSION}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\VoltSpace-${VERSION}"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\VoltSpace-${VERSION}"
Page license
LicenseData "${ROOT}\LICENSE"
Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  IfFileExists "$INSTDIR\*.*" 0 empty
    MessageBox MB_ICONSTOP "Please choose an empty folder to protect your files." /SD IDOK
    Abort
  empty:
  SetOutPath "$INSTDIR"
  File /r "${ROOT}\*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\VoltSpace ${VERSION}.lnk" "$INSTDIR\VoltSpace.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "VoltSpace ${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  !include "${REMOVE}"
  Delete "$SMPROGRAMS\VoltSpace ${VERSION}.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
