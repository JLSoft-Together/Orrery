param(
    [string]$Native = (Join-Path $PSScriptRoot '..\..\..\..\apps\win\release\Orrery_Setup_5.0.0.exe'),
    [string]$Tauri = '',
    [string]$TauriTag = 'v4.1.1',
    [switch]$Download
)
$ErrorActionPreference = 'Stop'
$stage = 'C:\OrreryInstallTest'
New-Item -ItemType Directory -Force $stage, "$stage\results" | Out-Null
if (-not (Test-Path $Native)) { throw "Native installer not found: $Native (run node scripts/dist-native.mjs --win --stable first)" }
Copy-Item $Native "$stage\native-setup.exe" -Force
if ($Download -and -not $Tauri) {
    $v = $TauriTag.TrimStart('v')
    gh release download $TauriTag --repo JLSoft-Together/Orrery --pattern "Orrery-Setup-$v.exe" --dir $stage --clobber
    $Tauri = Join-Path $stage "Orrery-Setup-$v.exe"
}
if (-not $Tauri -or -not (Test-Path $Tauri)) { throw 'Give -Tauri <Orrery-Setup-4.1.x.exe> or -Download' }
if ((Resolve-Path $Tauri).Path -ne (Join-Path $stage 'tauri-setup.exe')) { Copy-Item $Tauri "$stage\tauri-setup.exe" -Force }
Copy-Item (Join-Path $PSScriptRoot 'in-sandbox.ps1') "$stage\in-sandbox.ps1" -Force
Copy-Item (Join-Path $PSScriptRoot 'orrery-install.wsb') "$stage\orrery-install.wsb" -Force
Copy-Item (Join-Path $PSScriptRoot 'orrery-install-gui.wsb') "$stage\orrery-install-gui.wsb" -Force
Get-ChildItem $stage | Select-Object Name, Length | Format-Table -AutoSize
"Open $stage\orrery-install.wsb (silent run) or orrery-install-gui.wsb (you click the installer). Results: $stage\results"
