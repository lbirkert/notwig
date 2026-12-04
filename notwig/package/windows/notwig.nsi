Unicode true
ManifestDPIAware true

!ifndef VERSION
  !define VERSION "0.1.0"
!endif
!ifndef SRCDIR
  !error "SRCDIR must point at the staged notwig.exe directory"
!endif
!ifndef OUTFILE
  !define OUTFILE "Notwig-${VERSION}-Setup.exe"
!endif

Name "Notwig"
OutFile "${OUTFILE}"
InstallDir "$PROGRAMFILES64\Notwig"
InstallDirRegKey HKLM "Software\Notwig" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma

Page directory
Page instfiles

UninstPage uninstConfirm
UninstPage instfiles

Section "Notwig" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${SRCDIR}\notwig.exe"
  File "${__FILEDIR__}\notwig.ico"

  WriteRegStr HKLM "Software\Notwig" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig" \
    "DisplayName" "Notwig"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig" \
    "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig" \
    "Publisher" "Notwig"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig" \
    "DisplayIcon" "$INSTDIR\notwig.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig" \
    "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Notwig"
  CreateShortcut "$SMPROGRAMS\Notwig\Notwig.lnk" "$INSTDIR\notwig.exe"
  CreateShortcut "$DESKTOP\Notwig.lnk" "$INSTDIR\notwig.exe"

  WriteRegStr HKCR ".notwig" "" "Notwig.Project"
  WriteRegStr HKCR "Notwig.Project" "" "Notwig Project"
  WriteRegStr HKCR "Notwig.Project\DefaultIcon" "" "$INSTDIR\notwig.exe,0"
  WriteRegStr HKCR "Notwig.Project\shell\open\command" "" '"$INSTDIR\notwig.exe" "%1"'
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\notwig.exe"
  Delete "$INSTDIR\notwig.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\Notwig\Notwig.lnk"
  RMDir "$SMPROGRAMS\Notwig"
  Delete "$DESKTOP\Notwig.lnk"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Notwig"
  DeleteRegKey HKLM "Software\Notwig"
  DeleteRegKey HKCR ".notwig"
  DeleteRegKey HKCR "Notwig.Project"
SectionEnd
