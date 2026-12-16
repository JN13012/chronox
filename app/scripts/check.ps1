# Runs the checks a batch must pass before a commit: core tests, clippy
# (warnings are errors) and the interface build.
# Usage: .\scripts\check.ps1
$ErrorActionPreference = 'Stop'
$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (($env:Path -split ';') -contains $cargoBin)) { $env:Path = "$cargoBin;$env:Path" }
$app = Join-Path $PSScriptRoot '..'

function Invoke-Step([string]$Name, [scriptblock]$Command) {
    Write-Host "== $Name"
    & $Command
    if ($LASTEXITCODE -ne 0) { throw "$Name failed (exit code $LASTEXITCODE)." }
}

Push-Location (Join-Path $app 'src-tauri')
try {
    Invoke-Step 'cargo test' { cargo test --quiet }
    Invoke-Step 'cargo clippy' { cargo clippy --all-targets --quiet -- -D warnings }
} finally { Pop-Location }

Push-Location $app
try {
    Invoke-Step 'npm run build' { npm run build --silent }
} finally { Pop-Location }
Write-Host 'All checks passed.'
