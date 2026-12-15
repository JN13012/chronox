# Builds the release executable and the NSIS installer.
# Usage: .\scripts\build.ps1
$ErrorActionPreference = 'Stop'
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (($env:Path -split ';') -contains $cargoBin)) { $env:Path = "$cargoBin;$env:Path" }
Set-Location (Join-Path $PSScriptRoot '..')
npm run tauri build
