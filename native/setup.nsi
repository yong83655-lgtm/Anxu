Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
Name "案序 R 0.6.0"
OutFile "..\release\0.6.0\AnxuR_0.6.0_x64-setup.exe"
InstallDir "$LOCALAPPDATA\AnxuR-Native"
Icon "..\src-tauri\icons\icon.ico"
SetCompressor /SOLID lzma
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
Section "AnxuR"
  SetOutPath "$INSTDIR"
  File "..\release\0.6.0\AnxuR.exe"
  File "..\release\0.6.0\THIRD-PARTY-NOTICES.txt"
  File "使用说明.md"
  WriteUninstaller "$INSTDIR\Uninstall-AnxuR.exe"
  CreateShortcut "$SMPROGRAMS\案序 R 0.6.lnk" "$INSTDIR\AnxuR.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AnxuR-Native" "DisplayName" "案序 R 0.6.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AnxuR-Native" "DisplayIcon" "$INSTDIR\AnxuR.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AnxuR-Native" "UninstallString" '"$INSTDIR\Uninstall-AnxuR.exe"'
SectionEnd
Section "Uninstall"
  Delete "$SMPROGRAMS\案序 R 0.6.lnk"
  Delete "$INSTDIR\AnxuR.exe"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\使用说明.md"
  Delete "$INSTDIR\Uninstall-AnxuR.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\AnxuR-Native"
  RMDir "$INSTDIR"
SectionEnd
