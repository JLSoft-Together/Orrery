!define ORRERY_ELECTRON_GUID "ed94a9ba-cfb1-5245-8809-b9bd8561d205"
!define ORRERY_ELECTRON_UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ORRERY_ELECTRON_GUID}"
!define ORRERY_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define ORRERY_AUTOSTART_NAME "Orrery"
!define ORRERY_AUMID_KEY "Software\Classes\AppUserModelId\${ORRERY_APP_ID}"
!define /ifndef ORRERY_UNINSTALL_ROOT "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define /ifndef ORRERY_LEGACY_KEY_A "Orrery"
!define /ifndef ORRERY_LEGACY_KEY_B "dev.ccm.monitor"
!define /ifndef ORRERY_NATIVE_MAJOR 5
!define /ifndef ORRERY_LEGACY_WAIT_MS 60000
!define /ifndef ORRERY_KILL_WAIT_S 20
!define /ifndef ORRERY_PROC_NAMES "'orrery.exe','orrery-core.exe','orrery-bridge.exe'"
!define ORRERY_POWERSHELL "$SYSDIR\WindowsPowerShell\v1.0\powershell.exe"
!define ORRERY_PS_PROCS "$$d=$$env:ORRERY_DIR; if (-not $$d -or $$d.Length -lt 4) { exit 250 }; $$n=@(${ORRERY_PROC_NAMES}); $$f={ @(Get-CimInstance Win32_Process | Where-Object { $$_.ExecutablePath -and ($$n -contains $$_.Name.ToLowerInvariant()) -and $$_.ExecutablePath.StartsWith($$d, [StringComparison]::OrdinalIgnoreCase) }) }; $$p=& $$f; if ($$env:ORRERY_KILL -eq '1' -and $$p.Count -gt 0) { foreach ($$x in $$p) { Stop-Process -Id $$x.ProcessId -Force -ErrorAction SilentlyContinue }; $$t=(Get-Date).AddSeconds(${ORRERY_KILL_WAIT_S}); do { Start-Sleep -Milliseconds 250; $$p=& $$f } while ($$p.Count -gt 0 -and (Get-Date) -lt $$t) }; exit $$p.Count"

Var PassiveMode
Var OrreryRunBefore
Var OrreryHadLogin
Var OrreryUpdated
Var OrreryProcDir
Var OrreryProcKill
Var OrreryProcCount
Var OrreryCmd
Var OrreryExit
Var OrreryLegacyKey
Var OrreryLegacyDir
Var OrreryLegacyUninst
Var OrreryLegacyVersion
Var OrreryLegacyResult

!macro ORRERY_PROCS_FN UN
Function ${UN}OrreryProcs
  Push $0
  StrCpy $OrreryProcCount "error"
  StrCpy $0 $OrreryProcDir 1 -1
  ${If} $0 == "\"
    StrCpy $OrreryProcDir $OrreryProcDir -1
  ${EndIf}
  StrLen $0 $OrreryProcDir
  ${If} $0 >= 4
    System::Call 'kernel32::SetEnvironmentVariableW(w "ORRERY_DIR", w "$OrreryProcDir\")'
    System::Call 'kernel32::SetEnvironmentVariableW(w "ORRERY_KILL", w "$OrreryProcKill")'
    nsExec::Exec `"${ORRERY_POWERSHELL}" -NoProfile -NonInteractive -ExecutionPolicy Bypass -Command "${ORRERY_PS_PROCS}"`
    Pop $OrreryProcCount
  ${EndIf}
  Pop $0
FunctionEnd
!macroend
!insertmacro ORRERY_PROCS_FN ""
!insertmacro ORRERY_PROCS_FN "un."

Function OrreryCloseRunning
  StrCpy $OrreryProcKill 0
  Call OrreryProcs
  ${If} $OrreryProcCount == "0"
    Return
  ${EndIf}
  ${If} $OrreryProcCount == "error"
  ${OrIf} $OrreryProcCount == "250"
    DetailPrint "Could not list running ${PRODUCTNAME} processes in $OrreryProcDir ($OrreryProcCount)"
    Return
  ${EndIf}
  ${If} $OrreryUpdated != 1
  ${AndIfNot} ${Silent}
  ${AndIf} $PassiveMode != 1
    MessageBox MB_OKCANCEL|MB_ICONQUESTION "${PRODUCTNAME} is running from $OrreryProcDir.$\r$\n$\r$\nClick OK to close it and continue, or Cancel to stop.$\r$\nYour data in %LOCALAPPDATA%\ccm is kept." /SD IDOK IDOK orrery_close_ok
    Abort "${PRODUCTNAME} is still running, nothing was changed."
  ${EndIf}
  orrery_close_ok:
  DetailPrint "Closing ${PRODUCTNAME} running from $OrreryProcDir"
  StrCpy $OrreryProcKill 1
  Call OrreryProcs
  ${If} $OrreryProcCount != "0"
    Abort "Could not close ${PRODUCTNAME} in $OrreryProcDir ($OrreryProcCount left)."
  ${EndIf}
FunctionEnd

!if "${ORRERY_CHANNEL}" == "stable"
Function OrreryRunWait
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  Push $5
  StrCpy $OrreryExit "error"
  System::Call '*(i 68, p 0, p 0, p 0, i 0, i 0, i 0, i 0, i 0, i 0, i 0, i 0, &i2 0, &i2 0, p 0, p 0, p 0, p 0) p .r1'
  System::Call '*(p 0, p 0, i 0, i 0) p .r2'
  Push $OrreryCmd
  System::Call 'kernel32::CreateProcessW(p 0, w s, p 0, p 0, i 0, i 0x08000000, p 0, p 0, p r1, p r2) i .r0'
  ${If} $0 <> 0
    System::Call '*$2(p .r3, p .r4)'
    System::Call 'kernel32::WaitForSingleObject(p r3, i ${ORRERY_LEGACY_WAIT_MS}) i .r5'
    ${If} $5 = 0
      System::Call 'kernel32::GetExitCodeProcess(p r3, *i .r5)'
      StrCpy $OrreryExit $5
    ${Else}
      System::Call 'kernel32::TerminateProcess(p r3, i 1)'
      System::Call 'kernel32::WaitForSingleObject(p r3, i 5000)'
      StrCpy $OrreryExit "timeout"
    ${EndIf}
    System::Call 'kernel32::CloseHandle(p r3)'
    System::Call 'kernel32::CloseHandle(p r4)'
  ${EndIf}
  System::Free $1
  System::Free $2
  Pop $5
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

Function OrreryUnquote
  Exch $0
  Push $1
  Push $2
  StrCpy $1 $0 1
  ${If} $1 == '"'
    StrCpy $0 $0 "" 1
    StrCpy $2 0
    ${Do}
      StrCpy $1 $0 1 $2
      ${If} $1 == '"'
      ${OrIf} $1 == ""
        ${ExitDo}
      ${EndIf}
      IntOp $2 $2 + 1
    ${Loop}
    StrCpy $0 $0 $2
  ${EndIf}
  StrCpy $1 $0 1 -1
  ${If} $1 == "\"
    StrCpy $0 $0 -1
  ${EndIf}
  Pop $2
  Pop $1
  Exch $0
FunctionEnd

Function OrreryMajor
  Exch $0
  Push $1
  Push $2
  StrCpy $2 0
  ${Do}
    StrCpy $1 $0 1 $2
    ${If} $1 == "."
    ${OrIf} $1 == ""
      ${ExitDo}
    ${EndIf}
    IntOp $2 $2 + 1
  ${Loop}
  StrCpy $0 $0 $2
  IntOp $1 $0 + 0
  ${If} $0 == ""
  ${OrIf} "$1" != "$0"
    StrCpy $0 ""
  ${EndIf}
  Pop $2
  Pop $1
  Exch $0
FunctionEnd

Function OrreryProbeLegacy
  Push $0
  Push $1
  Push $2
  Push $3
  ReadRegStr $0 HKCU "${ORRERY_UNINSTALL_ROOT}\$OrreryLegacyKey" "DisplayVersion"
  ReadRegStr $1 HKCU "${ORRERY_UNINSTALL_ROOT}\$OrreryLegacyKey" "UninstallString"
  ReadRegStr $2 HKCU "${ORRERY_UNINSTALL_ROOT}\$OrreryLegacyKey" "InstallLocation"
  ${If} $0 != ""
  ${AndIf} $1 != ""
  ${AndIf} $2 != ""
    Push $0
    Call OrreryMajor
    Pop $3
    ${If} $3 != ""
    ${AndIf} $3 < ${ORRERY_NATIVE_MAJOR}
      Push $1
      Call OrreryUnquote
      Pop $1
      Push $2
      Call OrreryUnquote
      Pop $2
      ${If} $2 != ""
      ${AndIf} $1 == "$2\uninstall.exe"
      ${AndIf} ${FileExists} "$1"
        StrCpy $OrreryLegacyDir $2
        StrCpy $OrreryLegacyUninst $1
        StrCpy $OrreryLegacyVersion $0
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

Function OrreryDetectLegacy
  StrCpy $OrreryLegacyDir ""
  StrCpy $OrreryLegacyUninst ""
  StrCpy $OrreryLegacyVersion ""
  StrCpy $OrreryLegacyResult ""
  StrCpy $OrreryLegacyKey "${ORRERY_LEGACY_KEY_A}"
  Call OrreryProbeLegacy
  ${If} $OrreryLegacyDir == ""
    StrCpy $OrreryLegacyKey "${ORRERY_LEGACY_KEY_B}"
    Call OrreryProbeLegacy
  ${EndIf}
  ${If} $OrreryLegacyDir == ""
    StrCpy $OrreryLegacyKey ""
  ${EndIf}
FunctionEnd

Function OrreryRemoveTauriLeftovers
  Push $0
  Push $1
  Push $2
  StrCpy $0 $INSTDIR
  StrCpy $1 $0 1 -1
  ${If} $1 == "\"
    StrCpy $0 $0 -1
  ${EndIf}
  StrLen $1 $0
  ${If} $1 >= 4
  ${AndIf} $0 == $OrreryLegacyDir
    System::Call 'kernel32::GetFileAttributesW(w "$0\web") i .r1'
    IntOp $2 $1 & 0x410
    ${If} $2 = 0x10
      DetailPrint "Removing the Tauri web UI from $0\web"
      RMDir /r "$0\web"
    ${EndIf}
  ${EndIf}
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

Function OrreryRemoveLegacy
  ${If} $OrreryLegacyDir == ""
    Return
  ${EndIf}
  DetailPrint "Removing Orrery $OrreryLegacyVersion (Tauri) from $OrreryLegacyDir, data is kept"
  StrCpy $OrreryCmd '"$OrreryLegacyUninst" /S /UPDATE _?=$OrreryLegacyDir'
  Call OrreryRunWait
  ${If} $OrreryExit == "0"
    StrCpy $OrreryLegacyResult "removed"
    Delete "$OrreryLegacyUninst"
    Call OrreryRemoveTauriLeftovers
  ${Else}
    StrCpy $OrreryLegacyResult "failed $OrreryExit"
  ${EndIf}
  DetailPrint "Orrery $OrreryLegacyVersion (Tauri): $OrreryLegacyResult"
FunctionEnd

Function OrreryRemoveElectron
  Push $R0
  Push $R1
  Push $R2
  Push $R3
  Push $R4
  Push $R5
  Push $R6
  Push $R7
  Push $R8
  ReadRegStr $R7 HKCU "${ORRERY_RUN_KEY}" "dev.ccm.monitor"
  ReadRegStr $R0 HKCU "${ORRERY_ELECTRON_UNINSTALL}" "UninstallString"
  ReadRegStr $R1 HKCU "Software\${ORRERY_ELECTRON_GUID}" "InstallLocation"
  StrCpy $R4 $R1 1 -1
  ${If} $R4 == "\"
    StrCpy $R1 $R1 -1
  ${EndIf}
  StrCpy $R6 $INSTDIR
  StrCpy $R4 $R6 1 -1
  ${If} $R4 == "\"
    StrCpy $R6 $R6 -1
  ${EndIf}
  StrCpy $R5 ""
  StrCpy $R4 $R0 1
  ${If} $R4 == '"'
    StrCpy $R0 $R0 "" 1
    StrCpy $R3 0
    ${Do}
      StrCpy $R4 $R0 1 $R3
      ${If} $R4 == '"'
      ${OrIf} $R4 == ""
        ${ExitDo}
      ${EndIf}
      IntOp $R3 $R3 + 1
    ${Loop}
    StrCpy $R5 $R0 $R3
  ${EndIf}
  ${If} $R5 != ""
  ${AndIf} $R1 != ""
  ${AndIf} $R1 != $R6
    StrLen $R8 $R1
    IntOp $R8 $R8 + 1
    StrCpy $R4 $R5 $R8
    ${If} $R4 == "$R1\"
      DetailPrint "Removing the previous Orrery (Electron) from $R1"
      ClearErrors
      StrCpy $R2 ""
      ExecWait '"$R5" /S /KEEP_APP_DATA --updated _?=$R1' $R2
      ${If} $R2 == "0"
        Delete "$R1\Uninstall *.exe"
        RMDir "$R1"
        ${If} $R7 != ""
          StrCpy $OrreryHadLogin "1"
          DeleteRegValue HKCU "${ORRERY_RUN_KEY}" "dev.ccm.monitor"
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $R8
  Pop $R7
  Pop $R6
  Pop $R5
  Pop $R4
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
FunctionEnd
!endif

!macro ORRERY_ONINIT
  Push $R0
  Push $R1
  ReadRegStr $OrreryRunBefore HKCU "${ORRERY_RUN_KEY}" "${ORRERY_AUTOSTART_NAME}"
  StrCpy $OrreryUpdated 0
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "--updated" $R1
  ${IfNot} ${Errors}
    StrCpy $OrreryUpdated 1
  ${EndIf}
  ClearErrors
  !if "${ORRERY_CHANNEL}" == "stable"
    Call OrreryDetectLegacy
  !endif
  Pop $R1
  Pop $R0
!macroend

!macro ORRERY_SKIP_REINSTALL_PAGE
  ${If} $OrreryLegacyDir != ""
    Abort
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  StrCpy $OrreryHadLogin ""
  StrCpy $OrreryProcDir $INSTDIR
  Call OrreryCloseRunning
  !if "${ORRERY_CHANNEL}" == "stable"
    ${If} $OrreryLegacyDir != ""
      ${If} $OrreryLegacyDir != $OrreryProcDir
        StrCpy $OrreryProcDir $OrreryLegacyDir
        Call OrreryCloseRunning
      ${EndIf}
      Call OrreryRemoveLegacy
    ${EndIf}
    Call OrreryRemoveElectron
  !endif
  SetOutPath $INSTDIR
!macroend

!macro NSIS_HOOK_POSTINSTALL
  Push $R0
  Push $R1
  WriteRegStr HKCU "${ORRERY_AUMID_KEY}" "DisplayName" "${PRODUCTNAME}"
  ReadRegStr $R0 HKCU "${ORRERY_RUN_KEY}" "${ORRERY_AUTOSTART_NAME}"
  ${If} $R0 == ""
  ${AndIf} $OrreryRunBefore != ""
    StrCpy $R0 $OrreryRunBefore
  ${ElseIf} $R0 == ""
  ${AndIf} $OrreryHadLogin == "1"
    StrCpy $R0 '"$INSTDIR\${MAINBINARYNAME}.exe" --hidden'
  ${EndIf}
  ${If} $R0 != ""
  ${AndIf} $OrreryLegacyDir != ""
    StrCpy $R0 '"$INSTDIR\${MAINBINARYNAME}.exe" --hidden'
  ${EndIf}
  ${If} $R0 != ""
    WriteRegStr HKCU "${ORRERY_RUN_KEY}" "${ORRERY_AUTOSTART_NAME}" "$R0"
  ${EndIf}
  ${GetParameters} $R0
  ClearErrors
  ${GetOptions} $R0 "--force-run" $R1
  ${IfNot} ${Errors}
    Exec '"$INSTDIR\${MAINBINARYNAME}.exe"'
  ${EndIf}
  ClearErrors
  Pop $R1
  Pop $R0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  StrCpy $OrreryProcDir $INSTDIR
  StrCpy $OrreryProcKill 1
  Call un.OrreryProcs
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Push $R0
  DeleteRegKey HKCU "${ORRERY_AUMID_KEY}"
  ReadRegStr $R0 HKCU "${ORRERY_RUN_KEY}" "${ORRERY_AUTOSTART_NAME}"
  ${If} $R0 == '"$INSTDIR\${MAINBINARYNAME}.exe" --hidden'
  ${OrIf} $R0 == '$INSTDIR\${MAINBINARYNAME}.exe --hidden'
    DeleteRegValue HKCU "${ORRERY_RUN_KEY}" "${ORRERY_AUTOSTART_NAME}"
  ${EndIf}
  Pop $R0
!macroend
