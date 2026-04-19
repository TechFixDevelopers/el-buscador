; elBuscador custom NSIS install hooks.
;
; Runs as part of tauri-bundler's auto-generated installer. The macros
; NSIS_HOOK_PREINSTALL and NSIS_HOOK_POSTINSTALL are reserved by
; tauri-bundler for third-party extension.

!include "LogicLib.nsh"

!macro NSIS_HOOK_PREINSTALL
  ; Derive the src-tauri source directory at NSIS compile-time from the known
  ; MAINBINARYSRCPATH constant (set by tauri-bundler before invoking makensis).
  ; MAINBINARYSRCPATH = <src-tauri>\target\release\<binary>.exe
  ; We strip the trailing \target\release\<binary>.exe to get <src-tauri>.
  !searchreplace SRCTAURI_DIR "${MAINBINARYSRCPATH}" "\target\release\elbuscador.exe" ""

  ; --- Probe the registry for an existing Everything install.
  Var /GLOBAL EverythingAlreadyInstalled
  Var /GLOBAL EverythingInstallLocation
  StrCpy $EverythingAlreadyInstalled "0"
  StrCpy $EverythingInstallLocation ""

  ; HKLM: machine-wide
  ReadRegStr $0 HKLM "SOFTWARE\Everything" "InstallLocation"
  ${If} $0 != ""
    StrCpy $EverythingAlreadyInstalled "1"
    StrCpy $EverythingInstallLocation $0
  ${EndIf}

  ; HKCU: per-user
  ${If} $EverythingAlreadyInstalled == "0"
    ReadRegStr $0 HKCU "SOFTWARE\Everything" "InstallLocation"
    ${If} $0 != ""
      StrCpy $EverythingAlreadyInstalled "1"
      StrCpy $EverythingInstallLocation $0
    ${EndIf}
  ${EndIf}

  ${If} $EverythingAlreadyInstalled == "1"
    DetailPrint "Everything ya esta instalado - se omite la instalacion."
  ${Else}
    DetailPrint "Instalando Everything (motor de busqueda)..."

    ; The bundled EXE is embedded at NSIS compile-time via the File directive
    ; (addressing the source tree), and extracted at install time to $PLUGINSDIR
    ; (a scratch dir that the installer cleans up automatically on exit).

    SetOutPath "$PLUGINSDIR"
    File "/oname=Everything-Setup.exe" "${SRCTAURI_DIR}\installers\Everything-Setup.exe"

    ; /S = silent install. ExecWait blocks until Everything's installer finishes.
    ExecWait '"$PLUGINSDIR\Everything-Setup.exe" /S' $0
    ${If} $0 != 0
      MessageBox MB_OK|MB_ICONEXCLAMATION "La instalacion automatica de Everything fallo (codigo $0). elBuscador igual se instalara, pero tendras que instalar Everything manualmente desde https://www.voidtools.com/."
    ${EndIf}

    Delete "$PLUGINSDIR\Everything-Setup.exe"

    ; Re-read InstallLocation after fresh install to find the Everything.exe.
    ReadRegStr $EverythingInstallLocation HKLM "SOFTWARE\Everything" "InstallLocation"
    ${If} $EverythingInstallLocation == ""
      ReadRegStr $EverythingInstallLocation HKCU "SOFTWARE\Everything" "InstallLocation"
    ${EndIf}
  ${EndIf}

  ; CRITICAL: ensure the user-mode Everything.exe is launched. The Everything
  ; SDK (and therefore elBuscador) communicates with the USER-SESSION Everything
  ; via window messages — NOT with the service. If Everything is installed in
  ; service-only mode (which silent installs sometimes produce), no user-mode
  ; window exists, IPC times out, and file search returns no results.
  ; We fire and forget — the installer doesn't wait for Everything to exit.
  ; The `-startup` flag starts Everything minimized to the tray without a window.
  ${If} $EverythingInstallLocation != ""
    Exec '"$EverythingInstallLocation\Everything.exe" -startup'
  ${EndIf}

  ; CRITICAL: restore OUTDIR to $INSTDIR before returning so tauri-bundler's
  ; subsequent `File "${MAINBINARYSRCPATH}"` writes to the install dir and not
  ; to $PLUGINSDIR (which is cleaned on installer exit). Without this the main
  ; binary silently never lands in %LocalAppData%\elbuscador\.
  SetOutPath "$INSTDIR"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ; Copy Everything64.dll into the install directory's native/ subfolder.
  ; We bypass tauri-bundler's bundle.resources mechanism because it was failing
  ; with "Error abriendo archivo para escritura" on the user's machine when
  ; NSIS tried to extract to its temp scratch directory.
  ; SRCTAURI_DIR was already defined in PREINSTALL via !searchreplace.
  ; We re-derive it here because !macroend closes the scope.
  !searchreplace SRCTAURI_DIR_POST "${MAINBINARYSRCPATH}" "\target\release\elbuscador.exe" ""

  SetOutPath "$INSTDIR\native"
  File "${SRCTAURI_DIR_POST}\native\Everything64.dll"
!macroend
