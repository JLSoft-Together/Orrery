param(
    [ValidateSet('s1', 's2', 's3', 's4', 's5', 's6', 's7', 's9', 'cleanup')][string[]]$Only = @('s1', 's2', 's3', 's4', 's5', 's6', 's7'),
    [string]$Out = "$PSScriptRoot\..\out"
)
$ErrorActionPreference = 'Stop'
$env:JIN_RAW = '1'
$exe = Join-Path $(if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'F:\work\.cargo-target\orrery-gpui' }) 'debug\s4-tray-win.exe'
$env:S4_OUT = $Out
New-Item -ItemType Directory -Force $Out | Out-Null
$logPath = Join-Path $Out 's4.log'

function Epoch { [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
function Start-App([string]$mode, [int]$hold = 30, [string[]]$extra = @()) {
    Start-Process -FilePath $exe -ArgumentList (@($mode, '--hold', $hold) + $extra) -PassThru -WindowStyle Minimized
}
function Log-Rows([string]$event, [long]$since = 0) {
    if (-not (Test-Path $logPath)) { return @() }
    Get-Content $logPath | ForEach-Object {
        $f = $_ -split "`t", 5
        if ($f.Count -ge 5 -and $f[3] -eq $event -and [long]$f[0] -ge $since) { [pscustomobject]@{ Epoch = [long]$f[0]; Pid = $f[2]; Detail = $f[4] } }
    }
}
function Wait-Log([string]$event, [long]$since, [int]$sec = 20) {
    $end = (Get-Date).AddSeconds($sec)
    while ((Get-Date) -lt $end) {
        $r = @(Log-Rows $event $since)
        if ($r.Count -gt 0) { return $r }
        Start-Sleep -Milliseconds 100
    }
    return @()
}
function Say([string]$s) { Write-Output $s; Add-Content -Path (Join-Path $Out 'results.txt') -Value $s }

foreach ($s in $Only) {
    $t0 = Epoch
    switch ($s) {
        { $_ -in 's1', 's2', 's6' } {
            $p = Start-App $s
            if (-not $p.WaitForExit(90000)) { $p.Kill(); Say "$s TIMEOUT" }
            $ev = @{ s1 = 'S1_REBUILD_DONE'; s2 = 'S2_GATE'; s6 = 'S6_LEAK' }[$s]
            Log-Rows $ev $t0 | ForEach-Object { Say "$s $ev $($_.Detail)" }
        }
        's3' {
            $p = Start-App 's3' 40
            $shown = Wait-Log 'TOAST_SHOW' $t0 15
            Start-Sleep -Seconds 3
            $lat = @()
            foreach ($i in 1..5) {
                $a = Epoch
                Start-Process "orrery-s4://menu?pane=pane-a&key=$i"
                $rx = Wait-Log 'LINK_RX' $a 10 | Select-Object -First 1
                if ($rx) { $lat += ($rx.Epoch - $a) }
                Start-Sleep -Milliseconds 700
            }
            Say "s3 TOAST_SHOW rows=$(@($shown).Count) $($shown | ForEach-Object { $_.Detail })"
            Say "s3 protocol-launch latency_ms (ShellExecute to LINK_RX in primary) = $($lat -join ',')"
            $p.Kill()
        }
        's4' {
            $p = Start-App 's4' 5
            [void]$p.WaitForExit(20000)
            Start-Sleep -Seconds 1
            $a = Epoch
            Start-Process "orrery-s4://menu?pane=pane-b&key=1"
            $cold = Wait-Log 'LINK_COLD_HANDLED' $a 20 | Select-Object -First 1
            Say "s4 cold link handled: $(if ($cold) { "$($cold.Epoch - $a) ms after ShellExecute; $($cold.Detail)" } else { 'NOT HANDLED' })"
            Get-Process s4-tray-win -ErrorAction SilentlyContinue | Where-Object { $_.Id -ne $p.Id } | ForEach-Object { [void]$_.WaitForExit(25000) }
        }
        's5' {
            $p = Start-App 's5' 6
            [void]$p.WaitForExit(40000)
            Log-Rows 'S5_UNREGISTERED' $t0 | ForEach-Object { Say "s5 $($_.Detail)" }
            Log-Rows 'TOAST_SHOW' $t0 | ForEach-Object { Say "s5 $($_.Detail)" }
            Log-Rows 'S5_REGISTERED' $t0 | ForEach-Object { Say "s5 $($_.Detail)" }
        }
        's7' {
            $p = Start-App 'serve' 25
            Start-Sleep -Seconds 4
            $a = Epoch
            $second = Start-Process -FilePath $exe -ArgumentList @('orrery-s4://focus?pane=x') -PassThru -WindowStyle Minimized
            [void]$second.WaitForExit(10000)
            $rx = Wait-Log 'LINK_RX' $a 8 | Select-Object -First 1
            Say "s7 second exe exit=$($second.HasExited) code=$($second.ExitCode) elapsed_to_rx_ms=$(if ($rx) { $rx.Epoch - $a } else { 'none' }) first_pid=$($p.Id) rx_pid=$(if ($rx) { $rx.Pid })"
            Log-Rows 'LINK_FORWARDED' $a | ForEach-Object { Say "s7 forwarded by pid $($_.Pid)" }
            $p.Kill()
        }
        'cleanup' {
            $p = Start-App 'cleanup'
            [void]$p.WaitForExit(10000)
            Log-Rows 'CLEANUP' $t0 | ForEach-Object { Say "cleanup $($_.Detail)" }
        }
        's9' {
            $p = Start-App 's9' 60
            Say 's9 toast shown; needs manual reply (see REPORT)'
        }
    }
}
