# Imports the Chronox v0 history into the real Chronox database.
# Stops the Chronox built from this repository, backs up the database,
# imports (the v0 archive is only read), then starts Chronox again.
# Running it again replaces the imported history: no duplicates.
# Usage: .\scripts\import-v0.ps1
$ErrorActionPreference = 'Stop'
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (($env:Path -split ';') -contains $cargoBin)) { $env:Path = "$cargoBin;$env:Path" }
$app = Resolve-Path (Join-Path $PSScriptRoot '..')
$exe = Join-Path $app 'src-tauri\target\release\chronox.exe'
$v0 = Resolve-Path (Join-Path $app '..\..\Chronox-archives-privees\v0-database\chronox.db')
$dir = Join-Path $env:LOCALAPPDATA 'com.chronox.desktop'
$db = Join-Path $dir 'chronox.db'
if (-not (Test-Path $db)) { throw "No Chronox database at $db." }

$running = Get-Process -Name chronox -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
foreach ($p in $running) {
    Write-Host "Stopping Chronox (pid $($p.Id))..."
    Stop-Process -Id $p.Id -Confirm:$false
    $p.WaitForExit(10000) | Out-Null
}

$backup = Join-Path $dir ('backup-' + (Get-Date -Format 'yyyyMMdd-HHmmss'))
New-Item -ItemType Directory -Force $backup | Out-Null
Get-ChildItem $dir -File -Filter 'chronox.db*' | Copy-Item -Destination $backup
Write-Host "Database backup: $backup"

Push-Location (Join-Path $app 'src-tauri')
try {
    cargo run --quiet --release --bin import-v0 -- $v0 $db | Select-Object -First 6
    $failed = $LASTEXITCODE -ne 0
} finally {
    Pop-Location
}
if ($failed) { Write-Host 'Import failed: the database is unchanged (single transaction).' }
if (Test-Path $exe) { Start-Process $exe; Write-Host 'Chronox restarted.' }
