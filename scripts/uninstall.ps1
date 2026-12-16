# Removes linklet's registration and program files. Keeps your rules unless -RemoveRules.
# Pick a new default browser in Settings > Default apps afterwards.

param([switch]$RemoveRules)
$ErrorActionPreference = 'Stop'

$appName = 'linklet'
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\linklet'
$exePath = Join-Path $installDir 'linklet.exe'

Get-Process linklet -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exePath } |
    Stop-Process -Force

Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name $appName -ErrorAction SilentlyContinue
Remove-ItemProperty 'HKCU:\Software\RegisteredApplications' -Name $appName -ErrorAction SilentlyContinue
foreach ($key in "HKCU:\Software\Clients\StartMenuInternet\$appName", 'HKCU:\Software\Classes\linkletURL') {
    if (Test-Path $key) { Remove-Item $key -Recurse -Force }
}

Start-Sleep -Milliseconds 300
if (Test-Path $installDir) { Remove-Item $installDir -Recurse -Force }
Remove-Item (Join-Path $env:LOCALAPPDATA 'linklet') -Recurse -Force -ErrorAction SilentlyContinue

if ($RemoveRules) {
    Remove-Item (Join-Path $env:APPDATA 'linklet') -Recurse -Force -ErrorAction SilentlyContinue
}

Write-Host 'Uninstalled. Choose a new default browser in the Default apps page.'
Start-Process 'ms-settings:defaultapps'
