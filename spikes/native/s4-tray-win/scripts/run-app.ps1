param([string]$Mode, [int]$Hold = 30, [string]$Out = "$PSScriptRoot\..\out", [switch]$Wait)
$exe = Join-Path $(if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'F:\work\.cargo-target\orrery-gpui' }) 'debug\s4-tray-win.exe'
$env:S4_OUT = $Out
$p = Start-Process -FilePath $exe -ArgumentList @($Mode, '--hold', $Hold) -PassThru -WindowStyle Minimized
if ($Wait) { if (-not $p.WaitForExit(($Hold + 60) * 1000)) { $p.Kill() } }
$p.Id
