# Rebuilds Chronox and restarts it, after a backup of the database.
# Stops only the Chronox built from this repository (target\release).
# Usage: .\scripts\restart.ps1
$ErrorActionPreference = 'Stop'
$app = Resolve-Path (Join-Path $PSScriptRoot '..')
$exe = Join-Path $app 'src-tauri\target\release\chronox.exe'

$running = Get-Process -Name chronox -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
foreach ($p in $running) {
    Write-Host "Stopping Chronox (pid $($p.Id))..."
    Stop-Process -Id $p.Id -Confirm:$false
    $p.WaitForExit(10000) | Out-Null
}

$dir = Join-Path $env:LOCALAPPDATA 'com.chronox.desktop'
if (Test-Path (Join-Path $dir 'chronox.db')) {
    $backup = Join-Path $dir ('backup-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
    New-Item -ItemType Directory -Force $backup | Out-Null
    Get-ChildItem $dir -File -Filter 'chronox.db*' | Copy-Item -Destination $backup
    Write-Host "Database backup: $backup"
}

& (Join-Path $PSScriptRoot 'build.ps1')
if ($LASTEXITCODE -ne 0) { throw "Build failed: Chronox was not restarted." }
Start-Process $exe
Write-Host 'Chronox restarted.'
