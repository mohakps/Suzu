; Suzu per-user installer. No admin rights required.
; Build: makensis -DSUZU_EXE=..\target\x86_64-pc-windows-msvc\release\suzu.exe suzu.nsi
Unicode True
RequestExecutionLevel user
SetCompressor /SOLID lzma

!define APPNAME "Suzu"
!define VERSION "0.1.3-prototype"
!define PUBLISHER "mohakps"
!ifndef SUZU_EXE
  !define SUZU_EXE "..\target\x86_64-pc-windows-msvc\release\suzu.exe"
!endif

Name "${APPNAME} ${VERSION}"
OutFile "..\Suzu-Setup-${VERSION}.exe"
InstallDir "$LOCALAPPDATA\Programs\Suzu"
InstallDirRegKey HKCU "Software\Suzu" "InstallDir"
ShowInstDetails show
ShowUninstDetails show

VIProductVersion "0.1.3.0"
VIAddVersionKey "ProductName" "${APPNAME}"
VIAddVersionKey "FileDescription" "Suzu installer"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "CompanyName" "${PUBLISHER}"

Page directory
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File /oname=Suzu.exe "${SUZU_EXE}"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\Suzu"
  CreateShortcut "$SMPROGRAMS\Suzu\Suzu.lnk" "$INSTDIR\Suzu.exe"
  CreateShortcut "$SMPROGRAMS\Suzu\Uninstall Suzu.lnk" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Suzu" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "DisplayName" "Suzu"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "DisplayIcon" "$INSTDIR\Suzu.exe"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Suzu.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Suzu\Suzu.lnk"
  Delete "$SMPROGRAMS\Suzu\Uninstall Suzu.lnk"
  RMDir "$SMPROGRAMS\Suzu"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Suzu"
  DeleteRegKey HKCU "Software\Suzu"
SectionEnd
