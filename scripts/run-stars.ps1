# Local PC: run stars-loop for each language as its own detached process (survives closing this window).
param([string]$Out = "F:\sandbox\pl2pl\stars-out4", [int]$N = 5, [int]$Seed = 11)
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$root = "F:\sandbox\pl2pl\pl2pl-latest"
$bin = "$root\target\release\pl2pl.exe"
New-Item -ItemType Directory -Force $Out | Out-Null
foreach ($l in "c","go","c#","javascript","fortran","python") {
  $d = Join-Path $Out ($l -replace '#','sharp'); New-Item -ItemType Directory -Force $d | Out-Null
  Start-Process python -ArgumentList "-I","$root\scripts\stars-loop.py",$bin,$d,"--lang",$l,"--top","100","--n","$N","--seed","$Seed" `
    -WorkingDirectory $root -RedirectStandardOutput "$d\run.log" -RedirectStandardError "$d\run.err" -WindowStyle Hidden
}
Get-Process python | Select-Object Id,StartTime
