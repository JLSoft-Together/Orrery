param([ValidateSet('silent', 'gui', 'check')][string]$Mode = 'silent')
$ErrorActionPreference = 'Continue'
$stage = 'C:\OrreryInstallTest'
$app = Join-Path $env:LOCALAPPDATA 'Orrery'
$data = Join-Path $env:LOCALAPPDATA 'ccm'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$uninstKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Orrery'
$lnk = Join-Path ([Environment]::GetFolderPath('Programs')) 'Orrery.lnk'
$out = Join-Path $stage ("results\{0}-{1}.txt" -f $Mode, (Get-Date -Format 'yyyyMMdd-HHmmss'))
$script:fails = 0

function Write-Log([string]$t) { Add-Content -Path $out -Value $t; Write-Host $t }

function Get-LinkTarget([string]$p) {
    if (-not (Test-Path $p)) { return '' }
    (New-Object -ComObject WScript.Shell).CreateShortcut($p).TargetPath
}

function Write-Snapshot([string]$label) {
    Write-Log "== $label"
    $k = Get-ItemProperty $uninstKey -ErrorAction SilentlyContinue
    Write-Log ("uninstall key: {0} | {1} | {2}" -f $k.DisplayVersion, $k.UninstallString, $k.InstallLocation)
    Write-Log ("install dir: {0}" -f ((Get-ChildItem $app -Name -ErrorAction SilentlyContinue) -join ', '))
    Write-Log ("start menu: {0} -> {1}" -f (Test-Path $lnk), (Get-LinkTarget $lnk))
    Write-Log ("run Orrery: {0}" -f (Get-ItemProperty $runKey -ErrorAction SilentlyContinue).Orrery)
    Write-Log ("agent-monitor: {0}" -f (Get-ItemProperty 'HKCU:\Software\Classes\agent-monitor\shell\open\command' -ErrorAction SilentlyContinue).'(default)')
    Write-Log ("data marker: {0}" -f (Get-Content (Join-Path $data 'g2-marker.txt') -ErrorAction SilentlyContinue))
    $procs = Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath -like "$app\*" } | ForEach-Object { "$($_.Name)#$($_.ProcessId)" }
    Write-Log ("running from install dir: {0}" -f ($procs -join ', '))
}

function Test-Check([string]$name, [bool]$ok, [string]$got = '') {
    if ($ok) { Write-Log "PASS $name" } else { $script:fails++; Write-Log "FAIL $name ($got)" }
}

function Invoke-Setup([string]$exe, [string[]]$arguments) {
    $t = [Diagnostics.Stopwatch]::StartNew()
    $p = Start-Process $exe -ArgumentList $arguments -Wait -PassThru
    Write-Log ("{0} {1}: exit {2} in {3:n1} s" -f (Split-Path $exe -Leaf), ($arguments -join ' '), $p.ExitCode, $t.Elapsed.TotalSeconds)
    $p.ExitCode
}

function Test-Native([string]$label) {
    Write-Snapshot $label
    $k = Get-ItemProperty $uninstKey -ErrorAction SilentlyContinue
    Test-Check 'uninstall key DisplayVersion 5.x' ($k.DisplayVersion -like '5.*') $k.DisplayVersion
    Test-Check 'uninstall key points at install dir' ($k.UninstallString -eq "`"$app\uninstall.exe`"") $k.UninstallString
    foreach ($f in 'Orrery.exe', 'orrery-core.exe', 'orrery-bridge.exe', 'uninstall.exe', 'apk\orrery-remote.apk', 'layout-daemon\ccm-project-model.gradle') {
        Test-Check "file $f" (Test-Path (Join-Path $app $f))
    }
    Test-Check 'no Tauri web folder left' (-not (Get-ChildItem (Join-Path $app 'web') -Recurse -File -ErrorAction SilentlyContinue)) 'web\ still has files'
    Test-Check 'start menu Orrery.lnk -> native exe' ((Get-LinkTarget $lnk) -eq "$app\Orrery.exe") (Get-LinkTarget $lnk)
    Test-Check 'no extra Programs\Orrery\ folder' (-not (Test-Path (Join-Path ([Environment]::GetFolderPath('Programs')) 'Orrery\Orrery.lnk')))
    $run = (Get-ItemProperty $runKey -ErrorAction SilentlyContinue).Orrery
    Test-Check 'autostart kept and quoted' ($run -eq "`"$app\Orrery.exe`" --hidden") $run
    $cmd = (Get-ItemProperty 'HKCU:\Software\Classes\agent-monitor\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
    Test-Check 'agent-monitor:// -> native exe' ($cmd -eq "`"$app\Orrery.exe`" `"%1`"") $cmd
    Test-Check 'data marker kept' ((Get-Content (Join-Path $data 'g2-marker.txt') -ErrorAction SilentlyContinue) -eq 'keep-me') 'missing'
}

Write-Log "Orrery install test, mode $Mode, $(Get-Date -Format s)"

if ($Mode -ne 'check') {
    Test-Check 'tauri-setup.exe present' (Test-Path "$stage\tauri-setup.exe")
    Test-Check 'native-setup.exe present' (Test-Path "$stage\native-setup.exe")
    New-Item -ItemType Directory -Force $data | Out-Null
    Set-Content (Join-Path $data 'g2-marker.txt') 'keep-me'
    Invoke-Setup "$stage\tauri-setup.exe" @('/S') | Out-Null
    Set-ItemProperty $runKey -Name Orrery -Value "$app\Orrery.exe --hidden"
    if (Test-Path "$app\Orrery.exe") { Start-Process "$app\Orrery.exe" -ArgumentList '--hidden'; Start-Sleep -Seconds 10 }
    Write-Snapshot 'after Tauri install (app started)'
}

if ($Mode -eq 'gui') {
    Write-Log 'Now double-click C:\OrreryInstallTest\native-setup.exe, answer the close prompt, finish, then run:'
    Write-Log '  powershell -ExecutionPolicy Bypass -File C:\OrreryInstallTest\in-sandbox.ps1 -Mode check'
    Start-Process explorer.exe $stage
    return
}

if ($Mode -eq 'silent') {
    $code = Invoke-Setup "$stage\native-setup.exe" @('/S')
    Test-Check 'native /S exit 0' ($code -eq 0) "$code"
}

Test-Native 'after native install over Tauri'

$code = Invoke-Setup "$app\uninstall.exe" @('/S', "_?=$app")
Remove-Item "$app\uninstall.exe" -Force -ErrorAction SilentlyContinue
Write-Snapshot 'after native uninstall'
Test-Check 'uninstall exit 0' ($code -eq 0) "$code"
Test-Check 'uninstall key removed' (-not (Test-Path $uninstKey))
Test-Check 'Orrery.exe removed' (-not (Test-Path "$app\Orrery.exe"))
Test-Check 'start menu shortcut removed' (-not (Test-Path $lnk))
Test-Check 'autostart removed' (-not (Get-ItemProperty $runKey -ErrorAction SilentlyContinue).Orrery)
Test-Check 'data marker kept after uninstall' ((Get-Content (Join-Path $data 'g2-marker.txt') -ErrorAction SilentlyContinue) -eq 'keep-me') 'missing'

Set-ItemProperty $runKey -Name Orrery -Value "`"$app\Orrery.exe`" --hidden"
$code = Invoke-Setup "$stage\native-setup.exe" @('/S')
Test-Check 'reinstall /S exit 0' ($code -eq 0) "$code"
Test-Native 'after reinstall'

Write-Log ("DONE: {0} fail(s). Result file {1}" -f $script:fails, $out)
