# COBOL random test on the local PC: builds cobol_to if needed, then runs cobol-loop.py detached.
# Usage: powershell -ExecutionPolicy Bypass -File scripts\run-cobol.ps1 [-N 3] [-Seed 7]
param([int]$N = 3, [int]$Seed = 7, [string]$Out = "F:\sandbox\pl2pl\cobol-out")
$ErrorActionPreference = "Stop"
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$root = Split-Path -Parent $PSScriptRoot
$cobolDir = Join-Path $root "converters\cobol_to"
$exe = Join-Path $cobolDir "target\release\cobol_to.exe"
if (-not (Test-Path $exe)) {
    Push-Location $cobolDir
    cargo build --release
    Pop-Location
}
if (-not (Test-Path $exe)) { throw "cobol_to.exe was not built: $exe" }
# pl2pl web finds cobol_to next to pl2pl.exe or on PATH
$env:Path = (Split-Path $exe) + ";" + $env:Path
$pl2pl = Join-Path $root "target\release\pl2pl.exe"
New-Item -ItemType Directory -Force -Path $Out | Out-Null
$script = Join-Path $root "scripts\cobol-loop.py"
Start-Process python -ArgumentList @("-I", $script, $pl2pl, $Out, "--n", $N, "--seed", $Seed) `
    -RedirectStandardOutput (Join-Path $Out "run.log") -RedirectStandardError (Join-Path $Out "run.err") -WindowStyle Hidden
Write-Host "started: results in $Out\cobol-loop.jsonl, log $Out\run.log"
