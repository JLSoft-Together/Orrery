param(
    [string]$Exe = "F:\work\.cargo-target\orrery-gpui\release\s1-term-win.exe",
    [string]$Csv = "$PSScriptRoot\s1-2026-12-10.csv",
    [string[]]$Only = @(),
    [string]$PresentMon = "",
    [switch]$Load
)

$ErrorActionPreference = "Stop"
$script:LoadWait = 600
$bench = $PSScriptRoot
New-Item -ItemType Directory -Force "$bench\data" | Out-Null
if (-not (Test-Path "$bench\data\log100m.txt")) {
    & $Exe --gen-file "$bench\data\log100m.txt" --mb 100
}

function Run-Scenario {
    param([string]$Name, [string[]]$Extra = @(), [int]$TimeoutSec = 300, [switch]$Gpu)
    if ($Only.Count -gt 0 -and $Only -notcontains $Name) { return }
    Write-Host "== scenario $Name $($Extra -join ' ')"
    if ($Load) {
        & "$bench\load.ps1" -Csv $Csv -Tag "$Name$($Extra -join '')" -MaxWaitSec $script:LoadWait | Write-Host
        $script:LoadWait = 60
    }
    $out = "$bench\out.tmp"
    $err = "$bench\err.tmp"
    $args = @("--scenario", $Name, "--csv", $Csv) + $Extra
    $p = Start-Process $Exe -ArgumentList $args -PassThru -RedirectStandardOutput $out -RedirectStandardError $err
    $pm = $null
    if ($PresentMon -ne "" -and (Test-Path $PresentMon)) {
        $pm = Start-Process $PresentMon -ArgumentList @("--process_id", $p.Id, "--output_file", "$bench\presentmon-$Name.csv", "--terminate_on_proc_exit") -PassThru -WindowStyle Hidden
    }
    if ($Gpu) {
        Start-Sleep -Seconds 14
        try {
            $set = (Get-Counter "\GPU Process Memory(pid_$($p.Id)*)\Dedicated Usage" -ErrorAction Stop).CounterSamples
            $mb = ($set | Measure-Object CookedValue -Sum).Sum / 1MB
            Add-Content $Csv ("7-gpu,gpu_dedicated_memory,{0:N3},MiB,ghi lai,,`"PDH \GPU Process Memory(pid)\Dedicated Usage luc dang stream`"" -f $mb)
        } catch {
            Add-Content $Csv "7-gpu,gpu_dedicated_memory,0,MiB,ghi lai,khong do duoc,`"$($_.Exception.Message -replace '"', "'")`""
        }
    }
    if (-not $p.WaitForExit($TimeoutSec * 1000)) {
        $p.Kill()
        Add-Content $Csv "$Name,timeout,0,s,$TimeoutSec,khong,`"qua deadline`""
    }
    Get-Content $out | Write-Host
}

Run-Scenario "8" -TimeoutSec 600
Run-Scenario "7h" -TimeoutSec 120
Run-Scenario "5" -TimeoutSec 120
Run-Scenario "4" -TimeoutSec 180
Run-Scenario "3a" -TimeoutSec 120
Run-Scenario "3b" -TimeoutSec 120
Run-Scenario "2" -TimeoutSec 180
Run-Scenario "6" -TimeoutSec 120
Run-Scenario "1a" -Extra @("--no-window") -TimeoutSec 900
Run-Scenario "1a" -TimeoutSec 900
Run-Scenario "1b" -Extra @("--no-window") -TimeoutSec 900
Run-Scenario "1b" -TimeoutSec 900
Run-Scenario "7" -Extra @("--panes", "1") -TimeoutSec 120
Run-Scenario "7" -Extra @("--panes", "6") -TimeoutSec 120 -Gpu

if ($Only.Count -eq 0 -or $Only -contains "7") {
    $rows = Import-Csv $Csv
    $one = $rows | Where-Object { $_.scenario -eq "7-1pane" -and $_.metric -eq "ui_private_bytes_total" } | Select-Object -Last 1
    $six = $rows | Where-Object { $_.scenario -eq "7-6pane" -and $_.metric -eq "ui_private_bytes_total" } | Select-Object -Last 1
    if ($one -and $six) {
        $per = ([double]$six.value - [double]$one.value) / 5
        $ok = if ($per -le 15) { "dat" } else { "khong" }
        Add-Content $Csv ("7-ram,ram_per_pane_private_bytes,{0:N3},MiB,<=15,{1},`"(6 pane - 1 pane) / 5, process UI gom model + cache hinh + shaped lines`"" -f $per, $ok)
    }
}

if ($Only.Count -eq 0) { Add-Content $Csv "baseline,tauri_4_1_xterm_webgl,0,,,cho chu nhan,`"chua do: do tren Orrery 4.1 can instance rieng; khong dung instance cua chu nhan`""
}
Write-Host "xong, CSV: $Csv"
