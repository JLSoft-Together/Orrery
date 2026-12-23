Unicode true
SilentInstall silent
RequestExecutionLevel user
OutFile "${OUT}"
Name "Orrery hooks harness"

!include LogicLib.nsh
!include FileFunc.nsh

!define PRODUCTNAME "Orrery"
!define MAINBINARYNAME "Orrery"
!define ORRERY_CHANNEL "stable"
!define ORRERY_APP_ID "dev.ccm.monitor.hookstest"
!define ORRERY_KILL_WAIT_S 10
!define ORRERY_PROC_NAMES "'orreryg2t.exe','orreryg2t-core.exe'"
!include "${HOOKS}"

Var Out
Var Case
Var Args

!macro WriteLine TEXT
  FileWrite $9 "${TEXT}$\r$\n"
!macroend

!macro Major V
  Push "${V}"
  Call OrreryMajor
  Pop $0
  !insertmacro WriteLine "major[${V}]=$0"
!macroend

!macro Unquote V
  Push `${V}`
  Call OrreryUnquote
  Pop $0
  !insertmacro WriteLine "unquote[$0]"
!macroend

Section
  ${GetParameters} $Args
  ${GetOptions} $Args "--out=" $Out
  ${GetOptions} $Args "--case=" $Case
  FileOpen $9 $Out w
  ${If} $Case == "detect"
    Call OrreryDetectLegacy
    !insertmacro WriteLine "key=$OrreryLegacyKey"
    !insertmacro WriteLine "dir=$OrreryLegacyDir"
    !insertmacro WriteLine "uninst=$OrreryLegacyUninst"
    !insertmacro WriteLine "version=$OrreryLegacyVersion"
  ${ElseIf} $Case == "remove"
    ${GetOptions} $Args "--instdir=" $INSTDIR
    Call OrreryDetectLegacy
    Call OrreryRemoveLegacy
    !insertmacro WriteLine "dir=$OrreryLegacyDir"
    !insertmacro WriteLine "result=$OrreryLegacyResult"
    !insertmacro WriteLine "exit=$OrreryExit"
  ${ElseIf} $Case == "procs"
    ${GetOptions} $Args "--dir=" $OrreryProcDir
    ${GetOptions} $Args "--kill=" $OrreryProcKill
    Call OrreryProcs
    !insertmacro WriteLine "count=$OrreryProcCount"
  ${ElseIf} $Case == "close"
    ${GetOptions} $Args "--dir=" $OrreryProcDir
    StrCpy $OrreryUpdated 0
    Call OrreryCloseRunning
    !insertmacro WriteLine "count=$OrreryProcCount"
  ${ElseIf} $Case == "units"
    !insertmacro Major "4.1.0"
    !insertmacro Major "5.0.0"
    !insertmacro Major "10.2.3"
    !insertmacro Major "4"
    !insertmacro Major "abc"
    !insertmacro Major ""
    !insertmacro Major "4a.1"
    !insertmacro Major "04.1"
    !insertmacro Unquote `"C:\a b\uninstall.exe"`
    !insertmacro Unquote `"C:\a b\uninstall.exe" /S`
    !insertmacro Unquote `C:\a b\`
    !insertmacro Unquote `"C:\a b\"`
    !insertmacro Unquote `C:\plain\uninstall.exe`
  ${EndIf}
  FileClose $9
SectionEnd
