# Local PC: random high-star repos (COBOL/Perl/Laravel/Django/FastAPI) -> 5 target stacks, one detached process per source.
param([string]$Out = "F:\sandbox\pl2pl\stack-out", [int]$N = 2, [int]$Seed = 21)
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$root = "F:\sandbox\pl2pl\pl2pl-latest"
$bin = "$root\target\release\pl2pl.exe"
New-Item -ItemType Directory -Force $Out | Out-Null
foreach ($s in "cobol","perl","laravel","django","fastapi") {
  $d = Join-Path $Out $s; New-Item -ItemType Directory -Force $d | Out-Null
  Start-Process python -ArgumentList "-I","$root\scripts\stack-loop.py",$bin,$d,"--cat",$s,"--n","$N","--seed","$Seed" `
    -WorkingDirectory $root -RedirectStandardOutput "$d\run.log" -RedirectStandardError "$d\run.err" -WindowStyle Hidden
}
Get-Process python | Select-Object Id,StartTime
