Unicode true
SilentInstall silent
RequestExecutionLevel user
OutFile "${OUT}"
Name "Fake Tauri uninstaller"

!include LogicLib.nsh

Section
  FileOpen $0 "$EXEDIR\uninstall-args.txt" w
  FileWrite $0 "$CMDLINE"
  FileClose $0
  ${If} ${FileExists} "$EXEDIR\slow.flag"
    Sleep 8000
  ${EndIf}
  Delete "$EXEDIR\Orrery.exe"
  ${If} ${FileExists} "$EXEDIR\fail.flag"
    SetErrorLevel 2
  ${EndIf}
SectionEnd
