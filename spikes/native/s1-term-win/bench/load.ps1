param(
    [Parameter(Mandatory = $true)][string]$Csv,
    [Parameter(Mandatory = $true)][string]$Tag,
    [double]$Limit = 25,
    [int]$MaxWaitSec = 600
)

function Get-Load {
    $cpu = 1..5 | ForEach-Object { (Get-CimInstance Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'").PercentProcessorTime; Start-Sleep -Seconds 1 } | Measure-Object -Average
    $ram = (Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1024
    [pscustomobject]@{ Cpu = [math]::Round($cpu.Average, 1); Ram = [int]$ram }
}

$start = Get-Date
$l = Get-Load
while ($l.Cpu -gt $Limit -and ((Get-Date) - $start).TotalSeconds -lt $MaxWaitSec) {
    Start-Sleep -Seconds 20
    $l = Get-Load
}
$waited = [int]((Get-Date) - $start).TotalSeconds
$ok = if ($l.Cpu -le $Limit) { "dat" } else { "khong" }
$note = "RAM trong $($l.Ram) MiB; cho $waited s; $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
if (-not (Test-Path $Csv)) { Set-Content -Encoding utf8 $Csv "scenario,metric,value,unit,threshold,pass,note" }
Add-Content -Encoding utf8 $Csv ("load-{0},cpu_total_pct,{1},%,<={2},{3},`"{4}`"" -f $Tag, $l.Cpu, $Limit, $ok, $note)
Write-Output ("load {0}: cpu {1}% ram {2} MiB waited {3}s" -f $Tag, $l.Cpu, $l.Ram, $waited)
