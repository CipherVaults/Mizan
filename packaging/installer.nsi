Unicode True
Name "Mizan"
BrandingText "CipherVaults"
!define MIZAN_VERSION "1.2.0"
VIProductVersion "${MIZAN_VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "Mizan"
VIAddVersionKey /LANG=1033 "CompanyName" "CipherVaults"
VIAddVersionKey /LANG=1033 "FileDescription" "Mizan Setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${MIZAN_VERSION}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "Mohamed Sayed"
!ifndef MIZAN_SETUP
!define MIZAN_SETUP "Mizan-Setup.exe"
!endif
!ifndef MIZAN_EXE
!define MIZAN_EXE "..\target\release\mizan.exe"
!endif
OutFile "${MIZAN_SETUP}"
InstallDir "$LOCALAPPDATA\Programs\Mizan"
RequestExecutionLevel user
SetCompressor /SOLID lzma

!include "MUI2.nsh"
!define MUI_ICON "mizan.ico"
!define MUI_UNICON "mizan.ico"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Section "Mizan"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File /oname=mizan.exe "${MIZAN_EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$SMPROGRAMS\Mizan.lnk" "$INSTDIR\mizan.exe" "" "$INSTDIR\mizan.exe" 0
  CreateShortCut "$DESKTOP\Mizan.lnk" "$INSTDIR\mizan.exe" "" "$INSTDIR\mizan.exe" 0
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "DisplayName" "Mizan"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "DisplayVersion" "${MIZAN_VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "DisplayIcon" "$INSTDIR\mizan.exe,0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "Publisher" "CipherVaults"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$DESKTOP\Mizan.lnk"
  Delete "$SMPROGRAMS\Mizan.lnk"
  Delete "$INSTDIR\mizan.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Mizan"
SectionEnd
