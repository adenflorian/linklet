# Builds linklet (or uses the exe from a release zip), installs it for the current user and registers it as a browser choice.
# Nothing here needs admin rights; everything goes under HKCU and your user folders.
# Afterwards, pick "linklet" for http and https in the Default apps page this opens.

param([switch]$NoBuild)
$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path $PSScriptRoot
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\linklet'
$exePath = Join-Path $installDir 'linklet.exe'
$rulesDir = Join-Path $env:APPDATA 'linklet'
$rulesPath = Join-Path $rulesDir 'rules.txt'

$appName = 'linklet'
$progId = 'linkletURL'
$openCommand = "`"$exePath`" `"%1`""
$trayCommand = "`"$exePath`" --tray"

function Set-RegistryValue([string]$Path, [string]$Name, [string]$Value) {
    # Only create missing keys: New-Item -Force on an existing key would wipe its contents.
    if (-not (Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }
    Set-ItemProperty -Path $Path -Name $Name -Value $Value
}

# linklet used to be called Link Router: carry over its rules and remove its registration.
# Its old rules folder stays behind as a backup.
function Move-OldLinkRouterInstall {
    $oldRulesPath = Join-Path $env:APPDATA 'LinkRouter\rules.txt'
    $oldInstallDir = Join-Path $env:LOCALAPPDATA 'Programs\LinkRouter'
    $hasOldInstall = (Test-Path $oldRulesPath) -or (Test-Path $oldInstallDir)
    if (-not $hasOldInstall) { return }

    Get-Process linkrouter -ErrorAction SilentlyContinue | Stop-Process -Force
    if ((Test-Path $oldRulesPath) -and -not (Test-Path $rulesPath)) {
        Copy-Item $oldRulesPath $rulesPath
        Write-Host "Moved your Link Router rules to $rulesPath"
    }

    Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name 'LinkRouter' -ErrorAction SilentlyContinue
    Remove-ItemProperty 'HKCU:\Software\RegisteredApplications' -Name 'LinkRouter' -ErrorAction SilentlyContinue
    foreach ($oldKey in 'HKCU:\Software\Clients\StartMenuInternet\LinkRouter', 'HKCU:\Software\Classes\LinkRouterURL') {
        if (Test-Path $oldKey) { Remove-Item $oldKey -Recurse -Force }
    }
    Start-Sleep -Milliseconds 300
    Remove-Item $oldInstallDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item (Join-Path $env:LOCALAPPDATA 'LinkRouter') -Recurse -Force -ErrorAction SilentlyContinue
}

# A release zip ships linklet.exe at its root, so it installs without Rust.
$prebuiltExe = Join-Path $repoRoot 'linklet.exe'
$isReleaseZip = Test-Path $prebuiltExe
$builtExe = if ($isReleaseZip) { $prebuiltExe } else { Join-Path $repoRoot 'target\release\linklet.exe' }

if (-not ($NoBuild -or $isReleaseZip)) {
    cargo build --release --manifest-path (Join-Path $repoRoot 'Cargo.toml')
    if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }
}

# Stop the old tray so its exe can be replaced.
Get-Process linklet -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exePath } |
    Stop-Process -Force
Start-Sleep -Milliseconds 300

New-Item -ItemType Directory -Force $installDir | Out-Null
Copy-Item $builtExe $exePath -Force

New-Item -ItemType Directory -Force $rulesDir | Out-Null
Move-OldLinkRouterInstall
if (Test-Path $rulesPath) {
    Write-Host "Kept your existing rules: $rulesPath"
} else {
    Copy-Item (Join-Path $repoRoot 'config\rules.txt') $rulesPath
    Write-Host "Created rules: $rulesPath"
}

# The URL handler Windows calls with each clicked link.
$progIdKey = "HKCU:\Software\Classes\$progId"
Set-RegistryValue $progIdKey '(default)' 'linklet URL'
Set-RegistryValue "$progIdKey\DefaultIcon" '(default)' "$exePath,0"
Set-RegistryValue "$progIdKey\shell\open\command" '(default)' $openCommand

# Browser registration, so it appears in Settings > Default apps.
$clientKey = "HKCU:\Software\Clients\StartMenuInternet\$appName"
Set-RegistryValue $clientKey '(default)' 'linklet'
Set-RegistryValue "$clientKey\DefaultIcon" '(default)' "$exePath,0"
Set-RegistryValue "$clientKey\shell\open\command" '(default)' $trayCommand
Set-RegistryValue "$clientKey\Capabilities" 'ApplicationName' 'linklet'
Set-RegistryValue "$clientKey\Capabilities" 'ApplicationDescription' 'Opens each link in the right browser or Chrome profile.'
Set-RegistryValue "$clientKey\Capabilities" 'ApplicationIcon' "$exePath,0"
Set-RegistryValue "$clientKey\Capabilities\URLAssociations" 'http' $progId
Set-RegistryValue "$clientKey\Capabilities\URLAssociations" 'https' $progId
Set-RegistryValue 'HKCU:\Software\RegisteredApplications' $appName "Software\Clients\StartMenuInternet\$appName\Capabilities"

# Tray icon at sign-in, and now.
Set-RegistryValue 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' $appName $trayCommand
Start-Process $exePath -ArgumentList '--tray'

Write-Host "Installed: $exePath"
Write-Host 'Opening Default apps: set linklet as the default for HTTP and HTTPS.'
Start-Process "ms-settings:defaultapps?registeredAppUser=$appName"
