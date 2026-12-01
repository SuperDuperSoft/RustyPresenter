; RustyPresenter's Windows installer, made on a PC by make-installer.cmd (packaging/windows/make-installer.sh).
; Plain NSIS 3: only its own headers and its nsDialogs plugin. The CI release build uses cargo-packager's template (installer.nsi) instead; both
; install to the same folder under the same uninstall key, so either one upgrades the other.
;
;   makensis -DVERSION=1.0.0 -DVIVERSION=1.0.0.0 -DFILES_NSH=<files.nsh> -DUNFILES_NSH=<unfiles.nsh>
;            -DOUTFILE=<setup.exe> -DICON=<icon.ico> rustypresenter.nsi
;
; FILES_NSH holds the File lines for everything staged, UNFILES_NSH the matching Delete/RMDir lines, so the
; uninstaller removes only what was installed, never a whole folder. Files an earlier version shipped and this one
; does not are named in DELETE_DROPPED_FILES below.
;
; - Per user, no admin rights: %LOCALAPPDATA%\Programs\RustyPresenter.
; - Start menu and desktop shortcuts, an uninstaller, an entry in Settings > Apps.
; - The data folder %LOCALAPPDATA%\RustyPresenter is deleted only when the box on the uninstall page is ticked.
; - The firewall opening for phones is closed on uninstall when its box (ticked) stays ticked; Windows asks an administrator.
; - Running it again upgrades in place: same folder, same uninstall entry.

!ifndef VERSION
  !error "Pass -DVERSION=x.y.z"
!endif
!ifndef VIVERSION
  !error "Pass -DVIVERSION=x.y.z.w"
!endif
!ifndef FILES_NSH
  !error "Pass -DFILES_NSH=<file list>"
!endif
!ifndef UNFILES_NSH
  !error "Pass -DUNFILES_NSH=<uninstall list>"
!endif
!ifndef OUTFILE
  !error "Pass -DOUTFILE=<setup exe>"
!endif
!ifndef ICON
  !error "Pass -DICON=<icon.ico>"
!endif

Unicode true
ManifestDPIAware true
SetCompressor /SOLID lzma
RequestExecutionLevel user

!define PRODUCT "RustyPresenter"
!define PUBLISHER "RustyPresenter contributors"
!define EXE "rustypresenter.exe"
; The same key cargo-packager's template uses (Software\...\Uninstall\<productName>).
!define UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
; The app's data folder (src/server.rs data_dir). Never the program folder.
!define DATADIR "$LOCALAPPDATA\${PRODUCT}"

!include MUI2.nsh
!include nsDialogs.nsh
!include LogicLib.nsh
!include FileFunc.nsh

Name "${PRODUCT}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${PRODUCT}"
; An upgrade goes where the last install went.
InstallDirRegKey HKCU "${UNINSTKEY}" "InstallLocation"
BrandingText "${PRODUCT} ${VERSION}"
ShowInstDetails show
ShowUninstDetails show

VIProductVersion "${VIVERSION}"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "FileDescription" "${PRODUCT} installer"
VIAddVersionKey "CompanyName" "${PUBLISHER}"
VIAddVersionKey "LegalCopyright" "${PUBLISHER}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"

Var DeleteDataBox
Var DeleteData
Var FirewallBox
Var CloseFirewall

!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TEXT "This installs ${PRODUCT} ${VERSION} for you on this computer. It needs no administrator password.$\r$\n$\r$\nIf ${PRODUCT} is already installed, it is updated. Your songs, services and settings stay as they are.$\r$\n$\r$\nClose ${PRODUCT} before you go on."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Start ${PRODUCT} now"
; Phones (the remote, a phone camera or microphone) reach the app over the church's Wi-Fi. Windows' own question the
; first time the app runs lets it in on private networks only, and church Wi-Fi is often "public": this lets it in on
; both (Windows asks for an administrator's OK; without one, nothing changes and Settings offers it again).
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Let phones on the Wi-Fi reach ${PRODUCT} (Windows asks for an administrator's OK)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION LetPhonesIn
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
UninstPage custom un.DataPage un.DataPageLeave
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; The exe cannot be deleted while it runs, so a failed delete means the app is open.
!macro CLOSE_APP_FIRST UN
Function ${UN}CloseAppFirst
  retry:
  ${If} ${FileExists} "$INSTDIR\${EXE}"
    ClearErrors
    Delete "$INSTDIR\${EXE}"
    ${If} ${Errors}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${PRODUCT} is still open. Close it (and its room and stage screens), then click Retry." /SD IDCANCEL IDRETRY retry
      Abort "${PRODUCT} is still open."
    ${EndIf}
  ${EndIf}
FunctionEnd
!macroend
!insertmacro CLOSE_APP_FIRST ""
!insertmacro CLOSE_APP_FIRST "un."

; FILES_NSH and UNFILES_NSH list only this build's files, so a file an earlier version shipped and this one does not
; would stay behind, and with it the folder after an uninstall. These are such files: exact names, or the "libmpv-" and
; "pdfium-" prefixes make-installer.sh gives the libraries' notices; never a wildcard over the whole folder, which the
; user may share with other programs. Add a name here whenever make-installer.sh stops staging it.
!macro DELETE_DROPPED_FILES
  Delete "$INSTDIR\licenses\libmpv-*"
  Delete "$INSTDIR\licenses\pdfium-*"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\libstdc++-6.dll"
  Delete "$INSTDIR\libgcc_s_seh-1.dll"
  Delete "$INSTDIR\libwinpthread-1.dll"
!macroend

Function .onInit
  SetShellVarContext current
FunctionEnd

; The same rule as Settings → Remote and network → "Let phones in" (src/platform/firewall.rs `command`): the
; program's own rules go (a "keep out" rule Windows made when its question was cancelled wins over any other), then
; it is let in on private and public networks.
Function LetPhonesIn
  ExecShell "runas" "$SYSDIR\cmd.exe" '/c "netsh advfirewall firewall delete rule name=all program="$INSTDIR\${EXE}" dir=in & netsh advfirewall firewall add rule name="${PRODUCT}" dir=in action=allow program="$INSTDIR\${EXE}" enable=yes profile=private,public protocol=TCP & netsh advfirewall firewall add rule name="${PRODUCT}" dir=in action=allow program="$INSTDIR\${EXE}" enable=yes profile=private,public protocol=UDP"' SW_HIDE
FunctionEnd

; The program must never go into the data folder: the uninstaller would then share it.
Function .onVerifyInstDir
  ${If} "$INSTDIR" == "${DATADIR}"
    Abort
  ${EndIf}
FunctionEnd

Section "${PRODUCT}" SecMain
  SectionIn RO
  Call CloseAppFirst
  ; An upgrade: clear what the old version may have left that this one does not ship (FILES_NSH puts back the rest).
  ; Only over our own install (its uninstaller and our licence list; CloseAppFirst has already removed the exe),
  ; never in a folder that merely holds DLLs of the same name and some other program's uninstall.exe.
  ${If} ${FileExists} "$INSTDIR\uninstall.exe"
    ${If} ${FileExists} "$INSTDIR\licenses\THIRD-PARTY-LICENSES.txt"
      !insertmacro DELETE_DROPPED_FILES
    ${EndIf}
  ${EndIf}
  !include "${FILES_NSH}"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortCut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0
  CreateShortCut "$DESKTOP\${PRODUCT}.lnk" "$INSTDIR\${EXE}" "" "$INSTDIR\${EXE}" 0

  WriteRegStr HKCU "${UNINSTKEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTKEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTKEY}" "DisplayIcon" "$INSTDIR\${EXE}"
  WriteRegStr HKCU "${UNINSTKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTKEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTKEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTKEY}" "EstimatedSize" "$0"
SectionEnd

Function un.onInit
  SetShellVarContext current
FunctionEnd

; The data box is unticked unless the user ticks it; a silent uninstall (/S) never shows this page, so it keeps the data.
Function un.DataPage
  !insertmacro MUI_HEADER_TEXT "Your songs and services" "They are kept unless you tick the box."
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateLabel} 0 0 100% 40u "${PRODUCT} keeps your songs, services, pictures, videos, Bibles, settings and backups in this folder:$\r$\n${DATADIR}$\r$\n$\r$\nThey are kept, so a new install finds them again."
  Pop $0
  ${NSD_CreateCheckbox} 0 52u 100% 12u "Also &delete that folder and everything in it (this cannot be undone)"
  Pop $DeleteDataBox
  ${NSD_SetState} $DeleteDataBox ${BST_UNCHECKED}
  ; Ticked: with the program gone, the opening would let in whatever is later put at its path. A silent
  ; uninstall (/S) never shows this page, so it never asks for an administrator.
  ${NSD_CreateCheckbox} 0 70u 100% 12u "Also close the firewall opening for phones (Windows asks an administrator)"
  Pop $FirewallBox
  ${NSD_SetState} $FirewallBox ${BST_CHECKED}
  nsDialogs::Show
FunctionEnd

Function un.DataPageLeave
  ${NSD_GetState} $DeleteDataBox $DeleteData
  ${NSD_GetState} $FirewallBox $CloseFirewall
FunctionEnd

Section "Uninstall"
  Call un.CloseAppFirst
  ; The rules LetPhonesIn (or Settings, or Windows' own question) made for this program's path. Without an
  ; administrator's OK they stay; the uninstall goes on either way.
  ${If} $CloseFirewall == ${BST_CHECKED}
    DetailPrint "Asking Windows to close the firewall opening for phones (it needs an administrator's OK)"
    ExecShell "runas" "$SYSDIR\netsh.exe" 'advfirewall firewall delete rule name=all program="$INSTDIR\${EXE}" dir=in' SW_HIDE
  ${EndIf}
  !insertmacro DELETE_DROPPED_FILES
  !include "${UNFILES_NSH}"
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  Delete "$DESKTOP\${PRODUCT}.lnk"
  DeleteRegKey HKCU "${UNINSTKEY}"
  Delete "$INSTDIR\uninstall.exe"
  ; Only when empty: anything else in the folder was not ours.
  RMDir "$INSTDIR"
  ${If} $DeleteData == ${BST_CHECKED}
    DetailPrint "Deleting ${DATADIR}"
    RMDir /r "${DATADIR}"
  ${EndIf}
SectionEnd
