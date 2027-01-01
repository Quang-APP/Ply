; Makes the Windows installer from Linux (packaging/windows.sh): installs for one person, without administrator rights.
; It goes to the same folder as the installer that GitHub makes with ply.iss, and replaces that one.
Unicode true
ManifestDPIAware true
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
Name "Ply"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\Ply"
InstallDirRegKey HKCU "Software\Ply" "Dir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText " "
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Ply"
VIAddVersionKey "FileDescription" "Ply"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT"

!define MUI_ICON "ply.ico"
!define MUI_UNICON "ply.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ply.exe"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Vietnamese"
LangString Open ${LANG_VIETNAMESE} "Ply đang mở. Hãy đóng app rồi thử lại."
LangString Open ${LANG_ENGLISH} "Ply is running. Close it and try again."
LangString Arch ${LANG_ENGLISH} "Ply requires 64-bit Windows."
LangString Arch ${LANG_VIETNAMESE} "Ply cần Windows 64-bit."

!define UN "Software\Microsoft\Windows\CurrentVersion\Uninstall\Ply"

; Waits until the program can be written to, that is until it has ended.
!macro WaitForEnd un
Function ${un}WaitForEnd
  StrCpy $1 0
  ${DoWhile} ${FileExists} "$INSTDIR\ply.exe"
    ClearErrors
    FileOpen $0 "$INSTDIR\ply.exe" a
    ${IfNot} ${Errors}
      FileClose $0
      ${ExitDo}
    ${EndIf}
    IntOp $1 $1 + 1
    ${If} $1 > 60
      ${If} ${Silent}
        SetErrorLevel 2
        Quit
      ${EndIf}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(Open)" IDRETRY more
      Quit
      more:
      StrCpy $1 0
    ${EndIf}
    Sleep 250
  ${Loop}
FunctionEnd
!macroend
!insertmacro WaitForEnd ""
!insertmacro WaitForEnd "un."

Function .onInit
  ${IfNot} ${RunningX64}
    SetErrorLevel 1
    IfSilent +2
    MessageBox MB_OK|MB_ICONSTOP "$(Arch)"
    Quit
  ${EndIf}
  SetShellVarContext current
  SetRegView 64
FunctionEnd

Section
  SetShellVarContext current
  SetRegView 64
  SetOutPath "$INSTDIR"
  Call WaitForEnd
  ClearErrors
  File "/oname=ply.exe" "${EXE}"
  File "ply.ico"
  File /r "${DOCS}\*.*"
  ; What an earlier installer left: its own way to remove the app.
  Delete "$INSTDIR\unins000.exe"
  Delete "$INSTDIR\unins000.dat"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\{0290A581-EBF2-423D-B3C3-33767C563DAB}_is1"
  RMDir /r "$SMPROGRAMS\Ply"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Ply.lnk" "$INSTDIR\ply.exe" "" "$INSTDIR\ply.ico"
  WriteRegStr HKCU "Software\Ply" "Dir" "$INSTDIR"
  WriteRegStr HKCU "${UN}" "DisplayName" "Ply"
  WriteRegStr HKCU "${UN}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UN}" "DisplayIcon" "$INSTDIR\ply.ico"
  WriteRegStr HKCU "${UN}" "Publisher" "Quang-APP"
  WriteRegStr HKCU "${UN}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UN}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UN}" "NoModify" 1
  WriteRegDWORD HKCU "${UN}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UN}" "EstimatedSize" $0
  IfErrors 0 installed
  SetErrorLevel 3
  Abort "Ply could not complete installation."
  installed:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  Call un.WaitForEnd
  Delete "$INSTDIR\ply.exe"
  Delete "$INSTDIR\ply.ico"
  Delete "$INSTDIR\*.md"
  Delete "$INSTDIR\LICENSE"
  RMDir /r "$INSTDIR\assets\fonts"
  RMDir /r "$INSTDIR\assets\course"
  RMDir "$INSTDIR\assets"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Ply.lnk"
  DeleteRegKey HKCU "Software\Ply"
  DeleteRegKey HKCU "${UN}"
SectionEnd
